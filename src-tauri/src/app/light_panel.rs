//! The light quick panel: `hacd-light-panel` runs as a child process. We send it ready-made
//! card state as JSON lines and run the actions it reports; it never sees the HA token.

use super::AppState;
use super::flyout::{GAP, place};
use super::light_fetch::{self, Fetch};
use super::popup_geometry::{save_light_size, style_of};
use super::util::lock;
use super::windows::{Area, FLYOUT_WINDOW, monitor_at};
use crate::panel;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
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

/// A panel that ends with an error this soon could not open its window (no OpenGL 2, as in many VMs).
const START_LIMIT: Duration = Duration::from_secs(10);
/// It could not open its window: use the web panel until the app restarts or the setting is changed.
static BROKEN: AtomicBool = AtomicBool::new(false);

static PANEL: Mutex<Option<Panel>> = Mutex::new(None);
/// When the panel last closed or hid itself.
static LAST_EXIT: Mutex<Option<Instant>> = Mutex::new(None);

type Click = Option<(PhysicalPosition<f64>, Rect)>;

struct Panel {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    /// False while a kept panel is hidden.
    open: Arc<AtomicBool>,
    keep: bool,
}

impl Panel {
    fn running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn kill(mut self) {
        if self.running() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn binary() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    candidates(&exe, cfg!(debug_assertions)).find(|p| p.is_file())
}

/// Next to the app; in a dev checkout also the release build of `light-panel/`.
fn candidates(exe: &Path, dev: bool) -> impl Iterator<Item = PathBuf> {
    let beside = exe.parent().map(|dir| dir.join(BINARY));
    let checkout = exe.ancestors().nth(4).filter(|_| dev);
    let built = checkout.map(|dir| dir.join("light-panel/target/release").join(BINARY));
    beside.into_iter().chain(built)
}

pub fn available() -> bool {
    binary().is_some()
}

/// True while the panel is open, or closed itself an instant ago (see `flyout::was_open`).
pub fn was_open() -> bool {
    lock(&PANEL)
        .as_mut()
        .is_some_and(|p| p.running() && p.open.load(Ordering::SeqCst))
        || just_closed()
}

fn just_closed() -> bool {
    lock(&LAST_EXIT).is_some_and(|t| t.elapsed() < REOPEN_GUARD)
}

/// Hides a kept panel, ends any other. True if it was open.
pub fn close() -> bool {
    let mut panel = lock(&PANEL);
    let Some(mut p) = panel.take() else {
        return false;
    };
    let running = p.running();
    let open = running && p.open.swap(false, Ordering::SeqCst);
    if running && p.keep && (!open || write_line(&p.stdin, "\"hide\"").is_ok()) {
        *panel = Some(p);
    } else {
        p.kill();
    }
    open
}

/// Ends the panel, also a hidden one. The next one may try again after a failed start.
pub fn unload() {
    BROKEN.store(false, Ordering::SeqCst);
    if let Some(p) = lock(&PANEL).take() {
        p.kill();
    }
}

/// Closes the panel if it is open, else opens it. False: not available, use the web panel.
pub fn toggle(app: &AppHandle, click: Click) -> bool {
    if BROKEN.load(Ordering::SeqCst) {
        return false;
    }
    if close() || (click.is_some() && just_closed()) {
        return true;
    }
    let place = area(app, click);
    if reveal(app, &place) {
        return true;
    }
    let Some(path) = binary() else { return false };
    let keep = lock(&app.state::<AppState>().settings).flyout_light_keep_loaded;
    // Held while starting, so that `fall_back` finds the panel even if it ends at once.
    let mut panel = lock(&PANEL);
    match spawn(app, &path, &place, keep, click) {
        Ok(p) => *panel = Some(p),
        Err(e) => {
            log::error!("could not start the light panel: {e}");
            return false;
        }
    }
    true
}

/// Shows the hidden panel with the current state.
fn reveal(app: &AppHandle, place: &serde_json::Value) -> bool {
    let state = current_state(app);
    let show = serde_json::json!({ "show": place }).to_string();
    let mut panel = lock(&PANEL);
    let Some(mut p) = panel.take() else {
        return false;
    };
    if p.running() && write_line(&p.stdin, &state).is_ok() && write_line(&p.stdin, &show).is_ok() {
        p.open.store(true, Ordering::SeqCst);
        *panel = Some(p);
        return true;
    }
    p.kill();
    false
}

/// Opens the web panel if the light one ended with an error right after its start.
fn fall_back(app: &AppHandle, started: Instant, click: Click) {
    // Its output is closed, the process itself ends a moment later.
    std::thread::sleep(Duration::from_millis(100));
    let code = {
        let mut panel = lock(&PANEL);
        // Gone: we ended it ourselves.
        let Some(p) = panel.as_mut() else { return };
        // Still running: a newer panel.
        match p.child.try_wait() {
            Ok(Some(status)) if failed(status.success(), started.elapsed()) => status,
            _ => return,
        }
    };
    log::error!("the light panel could not open its window ({code}), using the web panel");
    BROKEN.store(true, Ordering::SeqCst);
    super::flyout::toggle(app, click);
}

fn failed(success: bool, ran: Duration) -> bool {
    !success && ran < START_LIMIT
}

fn spawn(
    app: &AppHandle,
    path: &PathBuf,
    place: &serde_json::Value,
    keep: bool,
    click: Click,
) -> std::io::Result<Panel> {
    let started = Instant::now();
    let mut child = Command::new(path)
        .args(["--place", &place.to_string()])
        .args(keep.then_some("--keep"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(std::io::ErrorKind::BrokenPipe.into());
    };
    let stdin = Arc::new(Mutex::new(stdin));
    let open = Arc::new(AtomicBool::new(true));
    let closed = Arc::new(AtomicBool::new(false));
    let (feed_app, feed_in, feed_open, done) =
        (app.clone(), stdin.clone(), open.clone(), closed.clone());
    std::thread::spawn(move || feed(&feed_app, &feed_in, &feed_open, &done));
    let (listen_app, listen_in, listen_open) = (app.clone(), stdin.clone(), open.clone());
    std::thread::spawn(move || {
        listen(&listen_app, stdout, &listen_in, &listen_open);
        closed.store(true, Ordering::Relaxed);
        fall_back(&listen_app, started, click);
    });
    Ok(Panel {
        child,
        stdin,
        open,
        keep,
    })
}

/// The free area next to the tray icon (bottom right without a click), in logical pixels. The
/// panel fits its height into it and sits at the edge near the icon, or fills a remembered size.
fn area(app: &AppHandle, click: Click) -> serde_json::Value {
    let style = style_of(app, FLYOUT_WINDOW);
    let saved = style.size.filter(|_| style.resizable);
    let (width, height) = saved.map_or(MAX_SIZE, |(w, h)| (f64::from(w), f64::from(h)));
    let Some(monitor) = monitor_at(app, click.as_ref().map(|(p, _)| *p)) else {
        return serde_json::json!({
            "width": width,
            "max_height": height,
            "fixed": saved.is_some(),
            "resizable": style.resizable,
        });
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
        (width * scale).min(work.w - 2.0 * GAP),
        (height * scale).min(work.h - 2.0 * GAP),
    );
    // A tray at the top opens the panel downwards.
    let at_top = anchor
        .as_ref()
        .is_some_and(|a| a.y + a.h / 2.0 < work.y + work.h / 2.0);
    let (x, y) = place(anchor, size, work);
    let logical = |v: f64| (v / scale) as i32;
    serde_json::json!({
        "x": logical(x),
        "y": logical(y),
        "width": logical(size.0),
        "max_height": logical(size.1),
        "at_top": at_top,
        "screen": ([work.x, work.y, work.w, work.h].map(logical)),
        "fixed": saved.is_some(),
        "resizable": style.resizable,
    })
}

/// Sends the card state whenever it changes, not while the panel is hidden. A write only fails after a change, so `closed`
/// ends the thread for a panel that closed while nothing changed.
fn feed(app: &AppHandle, stdin: &Mutex<ChildStdin>, open: &AtomicBool, closed: &AtomicBool) {
    let mut last = String::new();
    while !closed.load(Ordering::Relaxed) {
        if !open.load(Ordering::SeqCst) {
            // `reveal` sends a state of its own, so `last` is no longer what the panel shows.
            last.clear();
            std::thread::sleep(PUSH_EVERY);
            continue;
        }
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
        for card in light.cards.iter_mut().filter(|c| c.map.is_some()) {
            card.map = None;
            card.hint = panel::light::map_off_hint(de);
        }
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
/// `"hidden"`: a kept panel hid itself. `{"size": [w, h]}`: the user resized it.
/// `{"fetch": ...}` is answered by `light_fetch`. `{"action": {id, name, value}}` lines: the card
/// comes from the saved layout and the action is checked by `panel::request` like in the web panel,
/// so the panel never supplies a service call.
fn listen(
    app: &AppHandle,
    stdout: std::process::ChildStdout,
    stdin: &Arc<Mutex<ChildStdin>>,
    open: &AtomicBool,
) {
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
        if line == "\"hidden\"" {
            open.store(false, Ordering::SeqCst);
            *lock(&LAST_EXIT) = Some(Instant::now());
            continue;
        }
        let Ok(event) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        if let Some(size) = event.get("size") {
            if let Ok((w, h)) = serde_json::from_value(size.clone()) {
                save_light_size(app, w, h);
            }
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_installed_app_finds_the_panel_beside_it() {
        let found = |exe: &str, dev| candidates(Path::new(exe), dev).collect::<Vec<_>>();
        // The .deb puts both here: too few parents for the dev path.
        let beside = Path::new("/usr/bin").join(BINARY);
        assert_eq!(found("/usr/bin/hacd", true), std::slice::from_ref(&beside));
        assert_eq!(found("/usr/bin/hacd", false), [beside]);
        // An AppImage is mounted under /tmp, where others could place a program.
        assert_eq!(found("/tmp/.mount_x/usr/bin/hacd", false).len(), 1);
        assert_eq!(
            found("/src/hacd/src-tauri/target/debug/hacd", true)[1],
            Path::new("/src/hacd/light-panel/target/release").join(BINARY)
        );
    }

    #[test]
    fn only_an_early_error_counts_as_a_failed_start() {
        assert!(failed(false, Duration::from_secs(1)));
        assert!(!failed(true, Duration::from_secs(1)), "closed by the user");
        assert!(!failed(false, Duration::from_secs(60)), "ended later");
    }
}
