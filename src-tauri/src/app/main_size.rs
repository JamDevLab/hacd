//! Size of the settings window: remembered when it closes, kept within the screen when it opens.

use super::AppState;
use super::settings::MainWindow;
use super::util::lock;
use super::windows::{Area, MAIN_WINDOW, monitor_at};
use tauri::{AppHandle, Manager, Window, WindowEvent};

const DEFAULT: MainWindow = MainWindow {
    width: 1240.0,
    height: 840.0,
    maximized: false,
};
/// Title bar and borders, which the inner size does not include.
const FRAME: (f64, f64) = (16.0, 48.0);

/// `saved` or the default, never larger than `screen` (logical pixels).
fn fit(saved: Option<MainWindow>, screen: Option<(f64, f64)>) -> MainWindow {
    let s = saved.unwrap_or(DEFAULT);
    let (w, h) = screen.unwrap_or((f64::MAX, f64::MAX));
    MainWindow {
        width: s.width.min(w - FRAME.0),
        height: s.height.min(h - FRAME.1),
        ..s
    }
}

pub fn opening(app: &AppHandle) -> MainWindow {
    let screen = monitor_at(app, None).map(|m| {
        let (area, scale) = (Area::work_area(&m), m.scale_factor());
        (area.w / scale, area.h / scale)
    });
    fit(lock(&app.state::<AppState>().settings).main_window, screen)
}

pub fn on_event(window: &Window, event: &WindowEvent) {
    if window.label() != MAIN_WINDOW || !matches!(event, WindowEvent::CloseRequested { .. }) {
        return;
    }
    let (Ok(size), Ok(scale)) = (window.inner_size(), window.scale_factor()) else {
        return;
    };
    // A minimized window has no useful size.
    if window.is_minimized().unwrap_or(false) {
        return;
    }
    let size = size.to_logical::<f64>(scale);
    let maximized = window.is_maximized().unwrap_or(false);
    let state = window.state::<AppState>();
    let mut s = lock(&state.settings);
    // Maximized: keep the size to go back to.
    let before = s.main_window.unwrap_or(DEFAULT);
    let now = MainWindow {
        width: if maximized { before.width } else { size.width },
        height: if maximized {
            before.height
        } else {
            size.height
        },
        maximized,
    };
    if s.main_window == Some(now) {
        return;
    }
    s.main_window = Some(now);
    if let Err(e) = s.save(&state.settings_path) {
        log::warn!("could not save the window size: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_screen_limits_the_size() {
        let s = fit(None, Some((1280.0, 680.0)));
        assert_eq!((s.width, s.height), (1240.0, 632.0));
        let saved = MainWindow {
            width: 3000.0,
            height: 700.0,
            maximized: true,
        };
        let s = fit(Some(saved), Some((1920.0, 1040.0)));
        assert_eq!((s.width, s.height, s.maximized), (1904.0, 700.0, true));
        assert_eq!(fit(Some(saved), None), saved);
    }
}
