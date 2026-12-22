//! The OS asks the app to end (sign-out, shutdown).

/// Returns when the OS wants the process to end. Linux: SIGTERM, sent by systemd at sign-out and
/// shutdown. Windows: never returns, tao turns `WM_ENDSESSION` into `RunEvent::Exit` itself.
pub async fn requested() {
    #[cfg(target_os = "linux")]
    {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut term) => {
                if term.recv().await.is_some() {
                    return;
                }
            }
            Err(e) => log::warn!("no SIGTERM handler: {e}"),
        }
    }
    std::future::pending().await
}
