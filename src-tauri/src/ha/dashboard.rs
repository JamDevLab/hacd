//! Pure URL rules for the dashboard window: which page it opens and where it may navigate.

use thiserror::Error;
use url::{Origin, Url};

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum DashboardError {
    #[error("Home Assistant URL is not set")]
    NoHaUrl,
    #[error("not a valid URL")]
    Invalid,
    #[error("only http and https are allowed")]
    Scheme,
    #[error("must not contain a user name or password")]
    Credentials,
}

impl DashboardError {
    /// Stable id; the UI maps it to a translated message.
    pub fn code(self) -> &'static str {
        match self {
            Self::NoHaUrl => "no_ha_url",
            Self::Invalid => "invalid",
            Self::Scheme => "scheme",
            Self::Credentials => "credentials",
        }
    }
}

pub fn is_web(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.has_host()
}

/// The page to load: empty = the HA URL, a leading `/` or `?` = relative to it, else absolute.
/// Always http(s) and without credentials. Another host (for example the local address while HA is
/// set to its external one) is allowed; the settings page warns. Navigation is judged by the loaded
/// page's own origin (`classify`), and the window has no IPC.
pub fn resolve(ha_url: &str, dashboard_url: &str) -> Result<Url, DashboardError> {
    let ha = Url::parse(ha_url.trim()).map_err(|_| DashboardError::NoHaUrl)?;
    if !is_web(&ha) {
        return Err(DashboardError::NoHaUrl);
    }
    let input = dashboard_url.trim();
    let url = if input.is_empty() {
        ha.clone()
    } else if input.starts_with(['/', '?']) {
        ha.join(input).map_err(|_| DashboardError::Invalid)?
    } else {
        Url::parse(input).map_err(|_| DashboardError::Invalid)?
    };
    if !is_web(&url) {
        return Err(DashboardError::Scheme);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(DashboardError::Credentials);
    }
    Ok(url)
}

/// A full address on Home Assistant follows it to the address in use (`active`); others stay.
pub fn on_active(url: Url, ha_url: &str, active: &str) -> Url {
    match (Url::parse(ha_url.trim()), Url::parse(active)) {
        (Ok(ha), Ok(mut moved)) if ha.origin() == url.origin() => {
            moved.set_path(url.path());
            moved.set_query(url.query());
            moved.set_fragment(url.fragment());
            moved
        }
        _ => url,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nav {
    /// Same origin: let the dashboard navigate.
    Allow,
    /// Another web page: cancel and open it in the system browser.
    External,
    /// Anything else (javascript:, data:, file:, ...): cancel.
    Block,
}

pub fn classify(origin: &Origin, url: &Url) -> Nav {
    if !is_web(url) {
        Nav::Block
    } else if url.origin() == *origin && url.username().is_empty() && url.password().is_none() {
        Nav::Allow
    } else {
        Nav::External
    }
}

const MIN: (u32, u32) = (320, 240);
const MAX: (u32, u32) = (4000, 4000);
pub const DEFAULT_SIZE: (u32, u32) = (800, 600);

/// Keeps a saved or measured window size in a usable range.
pub fn clamp_size((w, h): (u32, u32)) -> (u32, u32) {
    (w.clamp(MIN.0, MAX.0), h.clamp(MIN.1, MAX.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HA: &str = "http://ha.local:8123";

    fn nav(url: &str) -> Nav {
        let origin = Url::parse(HA).unwrap().origin();
        classify(&origin, &Url::parse(url).unwrap())
    }

    #[test]
    fn same_origin_is_allowed() {
        assert_eq!(nav("http://ha.local:8123/lovelace/pc?kiosk"), Nav::Allow);
    }

    #[test]
    fn other_host_port_scheme_go_to_the_browser() {
        assert_eq!(nav("http://evil.com/"), Nav::External);
        assert_eq!(nav("http://ha.local:8124/"), Nav::External);
        assert_eq!(nav("https://ha.local:8123/"), Nav::External);
        assert_eq!(nav("http://ha.local/"), Nav::External);
    }

    #[test]
    fn userinfo_trick_is_not_same_origin() {
        assert_eq!(nav("http://ha.local:8123@evil.com/"), Nav::External);
        assert_eq!(nav("http://ha.local@evil.com:8123/"), Nav::External);
        assert_eq!(nav("http://user:pw@ha.local:8123/"), Nav::External);
    }

    #[test]
    fn non_web_schemes_are_blocked() {
        for u in [
            "javascript:alert(1)",
            "data:text/html,hi",
            "file:///etc/passwd",
            "about:blank",
            "blob:http://ha.local:8123/x",
        ] {
            assert_eq!(nav(u), Nav::Block, "{u}");
        }
    }

    #[test]
    fn a_full_address_follows_ha_to_its_second_address() {
        let moved =
            |url| on_active(Url::parse(url).unwrap(), HA, "https://ha.example/").to_string();
        assert_eq!(
            moved("http://ha.local:8123/pc/0?kiosk#a"),
            "https://ha.example/pc/0?kiosk#a"
        );
        assert_eq!(moved("http://other.local/x"), "http://other.local/x");
    }

    #[test]
    fn resolve_uses_ha_url_by_default_and_joins_paths() {
        assert_eq!(resolve(HA, "").unwrap().as_str(), "http://ha.local:8123/");
        assert_eq!(
            resolve(HA, "/lovelace/pc").unwrap().as_str(),
            "http://ha.local:8123/lovelace/pc"
        );
        assert_eq!(
            resolve(HA, "?kiosk").unwrap().as_str(),
            "http://ha.local:8123/?kiosk"
        );
        assert!(resolve(HA, "http://ha.local:8123/x").is_ok());
    }

    #[test]
    fn resolve_rejects_unsafe_urls_but_allows_another_host() {
        use DashboardError::*;
        assert_eq!(
            resolve(HA, "http://192.168.1.5:8123/").unwrap().host_str(),
            Some("192.168.1.5")
        );
        assert!(resolve(HA, "https://ha.local:8123/").is_ok());
        assert_eq!(
            resolve(HA, "http://ha.local:8123@evil.com"),
            Err(Credentials)
        );
        assert_eq!(resolve(HA, "javascript:alert(1)"), Err(Scheme));
        assert_eq!(resolve(HA, "ftp://ha.local:8123/"), Err(Scheme));
        assert_eq!(resolve(HA, "http://u:p@ha.local:8123/"), Err(Credentials));
        assert_eq!(resolve(HA, "not a url"), Err(Invalid));
        assert_eq!(resolve("", ""), Err(NoHaUrl));
        assert_eq!(resolve("ftp://x", ""), Err(NoHaUrl));
    }

    #[test]
    fn size_is_clamped() {
        assert_eq!(clamp_size((0, 0)), (320, 240));
        assert_eq!(clamp_size((700, 560)), (700, 560));
        assert_eq!(clamp_size((99999, 5000)), (4000, 4000));
    }
}
