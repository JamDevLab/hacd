//! The light quick panel: `hacd-light-panel` runs as a child process. We send it ready-made
//! card state as JSON lines and run the actions it reports; it never sees the HA token.

use super::AppState;
use super::flyout::{GAP, place};
use super::light_fetch::{self, Fetch};
use super::util::lock;
use super::windows::{Area, monitor_at};
use crate::panel;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, PhysicalPosition, Rect};

const BINARY: &str = if cfg!(windows) {
    "hacd-light-panel.exe"
} else {
    "hacd-light-panel"
};
/// Logical width and largest height; the panel is only as high as its cards need.
const MAX_SIZE: (f64, f64) = (340.0, 640.0);
const PUSH_EVERY: Duration = Duration::from_millis(1000);

/// A tray click first takes the focus (so the panel closes itself); that click must not reopen it.
const REOPEN_GUARD: Duration = Duration::from_millis(400);

static CHILD: Mutex<Option<Child>> = Mutex::new(None);
static LAST_EXIT: Mutex<Option<Instant>> = Mutex::new(None);

/// Next to the app; in a dev checkout the release build of `light-panel/`.
fn binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let beside = exe.parent()?.join(BINARY);
    let dev = exe
        .ancestors()
        .nth(4)?
        .join("light-panel/target/release")
        .join(BINARY);
    [beside, dev].into_iter().find(|p| p.is_file())
}

pub fn available() -> bool {
    binary().is_some()
}

/// True while the panel is open, or closed itself an instant ago (see `flyout::was_open`).
pub fn was_open() -> bool {
    lock(&CHILD)
        .as_mut()
        .is_some_and(|c| matches!(c.try_wait(), Ok(None)))
        || just_closed()
}

fn just_closed() -> bool {
    lock(&LAST_EXIT).is_some_and(|t| t.elapsed() < REOPEN_GUARD)
}

/// True if a running panel was closed.
pub fn close() -> bool {
    let Some(mut c) = lock(&CHILD).take() else {
        return false;
    };
    let running = matches!(c.try_wait(), Ok(None));
    if running {
        let _ = c.kill();
        let _ = c.wait();
    }
    running
}

/// Closes the panel if it is open, else opens it. False: not available, use the web panel.
pub fn toggle(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) -> bool {
    if close() || (click.is_some() && just_closed()) {
        return true;
    }
    let Some(path) = binary() else { return false };
    match spawn(app, &path, click) {
        Ok(c) => *lock(&CHILD) = Some(c),
        Err(e) => {
            log::error!("could not start the light panel: {e}");
            return false;
        }
    }
    true
}

fn spawn(
    app: &AppHandle,
    path: &PathBuf,
    click: Option<(PhysicalPosition<f64>, Rect)>,
) -> std::io::Result<Child> {
    let mut child = Command::new(path)
        .args(position(app, click))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let (stdin, stdout) = (child.stdin.take(), child.stdout.take());
    let closed = Arc::new(AtomicBool::new(false));
    if let (Some(stdin), Some(stdout)) = (stdin, stdout) {
        let stdin = Arc::new(Mutex::new(stdin));
        let (feed_app, feed_in, done) = (app.clone(), stdin.clone(), closed.clone());
        std::thread::spawn(move || feed(&feed_app, &feed_in, &done));
        let app = app.clone();
        std::thread::spawn(move || {
            listen(&app, stdout, &stdin);
            closed.store(true, Ordering::Relaxed);
        });
    }
    Ok(child)
}

/// Arguments for the free area next to the tray icon (bottom right without a click), in logical
/// pixels. The panel fits its height into it and sits at the edge near the icon.
fn position(app: &AppHandle, click: Option<(PhysicalPosition<f64>, Rect)>) -> Vec<String> {
    let Some(monitor) = monitor_at(app, click.as_ref().map(|(p, _)| *p)) else {
        return Vec::new();
    };
    let scale = monitor.scale_factor();
    let anchor = click.map(|(_, r)| {
        let (p, s) = (
            r.position.to_physical::<f64>(scale),
            r.size.to_physical::<f64>(scale),
        );
        Area {
            x: p.x,
            y: p.y,
            w: s.width,
            h: s.height,
        }
    });
    let work = Area::work_area(&monitor);
    let size = (
        MAX_SIZE.0 * scale,
        (MAX_SIZE.1 * scale).min(work.h - 2.0 * GAP),
    );
    // A tray at the top opens the panel downwards.
    let at_top = anchor
        .as_ref()
        .is_some_and(|a| a.y + a.h / 2.0 < work.y + work.h / 2.0);
    let (x, y) = place(anchor, size, work);
    let mut args = Vec::new();
    for (flag, v) in [("--x", x), ("--y", y), ("--max-height", size.1)] {
        args.extend([flag.to_string(), ((v / scale) as i32).to_string()]);
    }
    if at_top {
        args.push("--at-top".into());
    }
    args
}

/// Sends the card state whenever it changes. A write only fails after a change, so `closed`
/// ends the thread for a panel that closed while nothing changed.
fn feed(app: &AppHandle, stdin: &Mutex<ChildStdin>, closed: &AtomicBool) {
    let mut last = String::new();
    while !closed.load(Ordering::Relaxed) {
        let line = current_state(app);
        if line != last {
            if write_line(stdin, &line).is_err() {
                return;
            }
            last = line;
        }
        std::thread::sleep(PUSH_EVERY);
    }
}

fn write_line(stdin: &Mutex<ChildStdin>, line: &str) -> std::io::Result<()> {
    let mut stdin = lock(stdin);
    writeln!(stdin, "{line}").and_then(|()| stdin.flush())
}

/// Card state plus the header line.
#[derive(serde::Serialize)]
struct PanelState {
    status: &'static str,
    status_text: String,
    /// Empty: no dashboard button.
    dashboard_label: &'static str,
    notifications_label: &'static str,
    notifications: Vec<serde_json::Value>,
    #[serde(flatten)]
    light: panel::light::LightState,
}

fn current_state(app: &AppHandle) -> String {
    let state = app.state::<AppState>();
    let (layout, dashboard, map) = {
        let s = lock(&state.settings);
        (
            s.panel_layout.clone().unwrap_or_default(),
            s.dashboard_enabled,
            s.person_map,
        )
    };
    let (status, status_text) = lock(&state.status).summary();
    let de = crate::os::locale::is_german();
    let mut light = panel::light::state(&layout, &state.link.entities(), de);
    if !map {
        light.cards.iter_mut().for_each(|c| c.map = None);
    }
    serde_json::to_string(&PanelState {
        status,
        status_text,
        dashboard_label: match (dashboard, de) {
            (false, _) => "",
            (true, true) => "Dashboard öffnen",
            (true, false) => "Open dashboard",
        },
        notifications_label: if de {
            "Letzte Benachrichtigungen"
        } else {
            "Recent notifications"
        },
        notifications: super::notifications::latest(&state),
        light,
    })
    .unwrap_or_default()
}

/// `"settings"` and `"dashboard"` open that window, `"copyright"` the page of OpenStreetMap.
/// `{"fetch": ...}` is answered by `light_fetch`. `{"action": {id, name, value}}` lines: the card
/// comes from the saved layout and the action is checked by `panel::request` like in the web panel,
/// so the panel never supplies a service call.
fn listen(app: &AppHandle, stdout: std::process::ChildStdout, stdin: &Arc<Mutex<ChildStdin>>) {
    for line in BufReader::new(stdout).lines().map_while(Result::ok) {
        if line == "\"settings\"" {
            // Off this thread: building a window can wait for the main thread.
            let app = app.clone();
            tauri::async_runtime::spawn_blocking(move || super::windows::show_main(&app));
            continue;
        }
        if line == "\"dashboard\"" {
            close();
            super::dashboard::toggle_async(app, None);
            continue;
        }
        if line == "\"copyright\"" {
            let _ = super::ui_commands::open_osm_copyright();
            continue;
        }
        let Ok(event) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if let Some(fetch) = event.get("fetch") {
            if let Ok(fetch) = serde_json::from_value::<Fetch>(fetch.clone()) {
                let (app, stdin) = (app.clone(), stdin.clone());
                tauri::async_runtime::spawn(async move {
                    let line = light_fetch::answer(app, fetch).await.to_string();
                    // A big picture blocks until the panel has read it.
                    tauri::async_runtime::spawn_blocking(move || write_line(&stdin, &line));
                });
            }
            continue;
        }
        let Some(a) = event.get("action").cloned() else {
            continue;
        };
        let (Some(id), Some(name)) = (
            a.get("id").and_then(|v| v.as_str()),
            a.get("name").and_then(|v| v.as_str()),
        ) else {
            continue;
        };
        let value = a.get("value").filter(|v| !v.is_null());
        let state = app.state::<AppState>();
        let request = {
            let s = lock(&state.settings);
            s.panel_layout
                .as_ref()
                .and_then(|l| l.card(id))
                .and_then(
                    |c| match super::panel::run_local(app, c, &s.custom_commands) {
                        Some(done) => {
                            if let Err(e) = done {
                                log::warn!("light panel action failed: {e}");
                            }
                            None
                        }
                        None => panel::request(c, name, value).ok(),
                    },
                )
        };
        if let Some(request) = request {
            let link = state.link.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = link.call_service(request).await {
                    log::warn!("light panel action failed: {e}");
                }
            });
        }
    }
    *lock(&LAST_EXIT) = Some(Instant::now());
}
