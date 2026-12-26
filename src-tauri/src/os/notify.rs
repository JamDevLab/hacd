//! Native OS notifications with buttons: Windows toast (WinRT), Linux via the
//! freedesktop notification service (D-Bus). Other systems report "not available"
//! and the app falls back to its own toast window.

use super::OsError;
use std::path::PathBuf;

pub struct NativeNotification {
    pub title: String,
    pub body: String,
    /// Local image file; OS notifications cannot load URLs.
    pub image: Option<PathBuf>,
    /// (action id, button label)
    pub actions: Vec<(String, String)>,
    /// No sound from the notification system (the app plays its own, or none).
    pub silent: bool,
    /// Name of a system sound to play instead of the default one.
    pub sound_name: Option<String>,
}

/// Called with the action id when the user clicks one of the buttons.
pub type OnAction = Box<dyn FnOnce(String) + Send + 'static>;

/// Accepts only ids we put on the buttons (clicks on the body or "closed" are ignored).
fn known_action(actions: &[(String, String)], action: &str) -> bool {
    actions.iter().any(|(id, _)| id == action)
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::sync::lock;
    use std::sync::Mutex;
    use tauri_winrt_notification::Toast;

    pub fn available() -> bool {
        true
    }

    pub fn show(n: NativeNotification, on_action: OnAction) -> Result<(), OsError> {
        // Installed builds: the installer registers our identifier as AppUserModelID on the
        // Start menu shortcut. Dev builds are not installed, so borrow PowerShell's id.
        let app_id = if cfg!(debug_assertions) {
            Toast::POWERSHELL_APP_ID
        } else {
            crate::IDENTIFIER
        };
        let mut toast = Toast::new(app_id).title(&n.title).text1(&n.body);
        if n.silent {
            toast = toast.sound(None);
        } else if let Some(sound) = n.sound_name.as_deref().and_then(|s| s.try_into().ok()) {
            toast = toast.sound(Some(sound));
        }
        if let Some(img) = &n.image {
            toast = toast.image(img, "");
        }
        for (id, label) in &n.actions {
            toast = toast.add_button(label, id);
        }
        let actions = n.actions.clone();
        // WinRT wants an `Fn`; the handler runs at most once.
        let on_action = Mutex::new(Some(on_action));
        toast
            .on_activated(move |action| {
                if let Some(action) = action.filter(|a| known_action(&actions, a))
                    && let Some(f) = lock(&on_action).take()
                {
                    f(action);
                }
                Ok(())
            })
            .show()
            .map_err(|e| OsError::Notification(e.to_string()))
    }
}

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Notifications with buttons that wait for a click; each holds a thread.
    static WAITING: AtomicUsize = AtomicUsize::new(0);
    const MAX_WAITING: usize = 20;

    /// Services with `body-markup` read the body as simple HTML.
    pub(super) fn body(text: &str, capabilities: &[String]) -> String {
        if !capabilities.iter().any(|c| c == "body-markup") {
            return text.into();
        }
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// True if a notification service runs (missing in minimal Linux setups).
    pub fn available() -> bool {
        notify_rust::get_server_information().is_ok()
    }

    pub fn show(n: NativeNotification, on_action: OnAction) -> Result<(), OsError> {
        if !n.actions.is_empty() && WAITING.load(Ordering::Relaxed) >= MAX_WAITING {
            return Err(OsError::Notification("too many are open".into()));
        }
        // The D-Bus handle is not `Send`, and waiting for a click blocks: so the whole
        // notification lives on its own thread, which reports back whether showing worked.
        let (shown_tx, shown_rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let capabilities = notify_rust::get_capabilities().unwrap_or_default();
            let mut notification = notify_rust::Notification::new();
            notification
                .appname("HA Companion Desktop")
                .summary(&n.title)
                .body(&body(&n.body, &capabilities));
            if n.silent {
                notification.hint(notify_rust::Hint::SuppressSound(true));
            } else if let Some(name) = &n.sound_name {
                notification.sound_name(name);
            }
            if let Some(img) = &n.image {
                notification.image_path(&img.to_string_lossy());
            }
            for (id, label) in &n.actions {
                notification.action(id, label);
            }
            match notification.show() {
                Ok(handle) => {
                    let _ = shown_tx.send(Ok(()));
                    if !n.actions.is_empty() {
                        WAITING.fetch_add(1, Ordering::Relaxed);
                        handle.wait_for_action(|action| {
                            if known_action(&n.actions, action) {
                                on_action(action.to_string());
                            }
                        });
                        WAITING.fetch_sub(1, Ordering::Relaxed);
                    }
                }
                Err(e) => {
                    let _ = shown_tx.send(Err(OsError::Notification(e.to_string())));
                }
            }
        });
        shown_rx
            .recv()
            .unwrap_or_else(|_| Err(OsError::Notification("notification thread died".into())))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod imp {
    use super::*;

    // shortcut: macOS not implemented, upgrade when macOS CI exists.
    pub fn available() -> bool {
        false
    }

    pub fn show(_: NativeNotification, _: OnAction) -> Result<(), OsError> {
        Err(OsError::Notification("not supported on this OS".into()))
    }
}

pub use imp::{available, show};

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn text_from_ha_is_no_markup() {
        let text = "<b>5 < 6</b> & more";
        assert_eq!(imp::body(text, &["body".into()]), text);
        assert_eq!(
            imp::body(text, &["body".into(), "body-markup".into()]),
            "&lt;b&gt;5 &lt; 6&lt;/b&gt; &amp; more"
        );
    }

    #[test]
    fn only_our_button_ids_count_as_actions() {
        let n = NativeNotification {
            title: "t".into(),
            body: "b".into(),
            image: None,
            actions: vec![("OPEN".into(), "Open".into())],
            silent: false,
            sound_name: None,
        };
        assert!(known_action(&n.actions, "OPEN"));
        assert!(!known_action(&n.actions, "default"));
        assert!(!known_action(&n.actions, "__closed"));
    }
}
