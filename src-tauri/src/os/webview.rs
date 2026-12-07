//! Pausing a hidden webview to save RAM and CPU.

use tauri::WebviewWindow;

/// Windows: WebView2 not visible, low memory target, suspended (resumed again on show).
#[cfg(windows)]
pub fn set_paused(window: &WebviewWindow, paused: bool) {
    let result = window.with_webview(move |wv| {
        if let Err(e) = unsafe { apply(&wv.controller(), paused) } {
            log::warn!("webview pause={paused}: {e}");
        }
    });
    if let Err(e) = result {
        log::warn!("webview pause={paused}: {e}");
    }
}

#[cfg(windows)]
unsafe fn apply(
    controller: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    paused: bool,
) -> windows::core::Result<()> {
    use webview2_com::Microsoft::Web::WebView2::Win32::*;
    use webview2_com::TrySuspendCompletedHandler;
    use windows::core::Interface;
    unsafe {
        let core = controller.CoreWebView2()?;
        let level = if paused {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        };
        if paused {
            controller.SetIsVisible(false)?;
            if let Ok(w) = core.cast::<ICoreWebView2_19>() {
                w.SetMemoryUsageTargetLevel(level)?;
            }
            if let Ok(w) = core.cast::<ICoreWebView2_3>() {
                w.TrySuspend(&TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(()))))?;
            }
        } else {
            if let Ok(w) = core.cast::<ICoreWebView2_3>() {
                w.Resume()?;
            }
            controller.SetIsVisible(true)?;
            if let Ok(w) = core.cast::<ICoreWebView2_19>() {
                w.SetMemoryUsageTargetLevel(level)?;
            }
        }
    }
    Ok(())
}

// shortcut: Linux/macOS only hide the window; WebKitGTK/WKWebView have no suspend API, upgrade
// if idle CPU/RAM of the hidden dashboard turns out to matter there.
#[cfg(not(windows))]
pub fn set_paused(_window: &WebviewWindow, _paused: bool) {}
