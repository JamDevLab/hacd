//! Keeps the token and the webhook id away from a local `http` address while the PC is on a foreign Wi-Fi:
//! any device there can have the same address and pass for Home Assistant.

use super::HaError;
use super::client::parse_base_url;
use crate::sync::lock;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};
use url::Url;

type Names = Box<dyn Fn(&Url) -> Option<Vec<String>> + Send + Sync>;

pub struct Guard {
    /// Wi-Fi names the address may be used on; `None`: anywhere.
    pub names: Names,
    /// Name of the connected Wi-Fi. Blocking.
    pub wifi: fn() -> Option<String>,
}

static GUARD: OnceLock<Guard> = OnceLock::new();
/// Wall clock, because it goes on in standby: after that the name must be read again.
static LAST: Mutex<Option<(SystemTime, Option<String>)>> = Mutex::new(None);
static READING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

pub fn install(guard: Guard) {
    let _ = GUARD.set(guard);
}

/// The rule for `url`: only the first address, only if it is plain `http`, and only if there is a second one to
/// use instead (with a VPN the local address is right on a foreign Wi-Fi too). A `dashboard` with its own `http`
/// address counts as well: its page has a login that a device with the same address could read. The second address
/// never counts, else nothing would be left to use away from home.
pub fn names(
    first: &str,
    second: &str,
    dashboard: &str,
    home_wifi: &[String],
    url: &Url,
) -> Option<Vec<String>> {
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    let is = |address: &str| parse_base_url(address).is_ok_and(|a| a.origin() == url.origin());
    let on_first = is(first);
    let own_dashboard = !on_first
        && !is(second)
        && Url::parse(dashboard.trim()).is_ok_and(|d| d.origin() == url.origin());
    let applies = url.scheme() == "http"
        && !local
        && !home_wifi.is_empty()
        && (own_dashboard || on_first && !second.is_empty());
    applies.then(|| home_wifi.to_vec())
}

/// Call right before sending a secret to `url`.
/// shortcut: a Wi-Fi with the name of the one at home passes, and so does one whose name cannot be read; https
/// on both addresses rules that out.
pub async fn check(url: &Url) -> Result<(), HaError> {
    let Some((guard, names)) = GUARD.get().and_then(|g| Some((g, (g.names)(url)?))) else {
        return Ok(());
    };
    if foreign(&names, current(guard.wifi).await.as_deref()) {
        return Err(HaError::ForeignWifi);
    }
    Ok(())
}

/// Like `check`, without waiting: judges by the Wi-Fi name that was read last.
pub fn was_foreign(url: &Url) -> bool {
    let names = GUARD.get().and_then(|g| (g.names)(url));
    let last = lock(&LAST).clone().and_then(|(_, ssid)| ssid);
    names.is_some_and(|n| foreign(&n, last.as_deref()))
}

/// Without a Wi-Fi name (cable, or it cannot be read) nothing is foreign.
fn foreign(names: &[String], ssid: Option<&str>) -> bool {
    ssid.is_some_and(|s| !names.iter().any(|n| n == s))
}

async fn current(read: fn() -> Option<String>) -> Option<String> {
    let _one_at_a_time = READING.lock().await;
    if let Some((at, ssid)) = lock(&LAST).clone() {
        // "No Wi-Fi" may be a PC that is just waking up and about to join one.
        let valid = Duration::from_secs(if ssid.is_some() { 10 } else { 1 });
        if at.elapsed().is_ok_and(|age| age < valid) {
            return ssid;
        }
    }
    let ssid = tokio::task::spawn_blocking(read).await.ok().flatten();
    *lock(&LAST) = Some((SystemTime::now(), ssid.clone()));
    ssid
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ha::client::HaClient;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const FIRST: &str = "http://192.168.1.10:8123";
    const SECOND: &str = "https://ha.example.org";

    fn rule(first: &str, second: &str, home: &[&str], url: &str) -> bool {
        let home: Vec<String> = home.iter().map(|s| s.to_string()).collect();
        names(first, second, "", &home, &parse_base_url(url).unwrap()).is_some()
    }

    #[test]
    fn a_dashboard_with_its_own_http_address_is_guarded() {
        let rule = |first: &str, dashboard: &str, url: &str| {
            let url = parse_base_url(url).unwrap();
            names(first, "", dashboard, &["Home".into()], &url).is_some()
        };
        let page = format!("{FIRST}/lovelace/0");
        assert!(rule(SECOND, &page, FIRST));
        assert!(!rule(SECOND, &page, SECOND));
        assert!(!rule(SECOND, "/lovelace/0", FIRST));
        assert!(!rule(
            SECOND,
            "https://192.168.1.10",
            "https://192.168.1.10"
        ));
        // A dashboard on the second address must not block the connection that uses it.
        let vpn = "http://100.64.0.5:8123";
        let at_vpn = parse_base_url(vpn).unwrap();
        let home = ["Home".to_string()];
        assert!(names(FIRST, vpn, vpn, &home, &at_vpn).is_none());
        // Home Assistant itself without a second address stays usable, also through a VPN.
        assert!(!rule(FIRST, &page, FIRST));
    }

    #[test]
    fn only_a_local_http_address_with_an_alternative_is_guarded() {
        assert!(rule(FIRST, SECOND, &["Home"], FIRST));
        assert!(!rule(FIRST, SECOND, &["Home"], SECOND));
        assert!(!rule(FIRST, "", &["Home"], FIRST));
        assert!(!rule(FIRST, SECOND, &[], FIRST));
        assert!(!rule(SECOND, FIRST, &["Home"], SECOND));
        let here = "http://localhost:8123";
        assert!(!rule(here, SECOND, &["Home"], here));
    }

    #[test]
    fn a_known_or_missing_wifi_name_is_not_foreign() {
        let home = ["Home".to_string(), "Home 5G".to_string()];
        assert!(!foreign(&home, Some("Home 5G")));
        assert!(!foreign(&home, None));
        assert!(foreign(&home, Some("Cafe")));
    }

    /// The guard is global, so this one covers only addresses with this path.
    #[tokio::test]
    async fn nothing_secret_reaches_a_guarded_address() {
        install(Guard {
            names: Box::new(|u| {
                u.path()
                    .starts_with("/guarded")
                    .then(|| vec!["Home".into()])
            }),
            wifi: || Some("Cafe".into()),
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let guarded = HaClient::new(&format!("{url}/guarded")).unwrap();
        let body = serde_json::json!({});
        for result in [
            guarded.webhook(&"a".repeat(32), &body).await.map(|_| ()),
            guarded.get_json("t", "api/").await.map(|_| ()),
            guarded.post_json("t", "api/", &body).await.map(|_| ()),
            guarded.fetch_image("t", "/a.png", false).await.map(|_| ()),
        ] {
            assert!(matches!(result, Err(HaError::ForeignWifi)));
        }
        assert!(was_foreign(guarded.base_url()));

        // The first connection the server sees is the one of the address without a guard.
        let open = HaClient::new(&url).unwrap();
        let answer = tokio::spawn(async move { open.get_json("t", "open").await });
        let (mut s, _) = listener.accept().await.unwrap();
        let mut buf = [0; 1024];
        let n = s.read(&mut buf).await.unwrap();
        assert!(String::from_utf8_lossy(&buf[..n]).starts_with("GET /open"));
        let ok = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\n{}";
        s.write_all(ok.as_bytes()).await.unwrap();
        assert!(answer.await.unwrap().is_ok());
    }
}
