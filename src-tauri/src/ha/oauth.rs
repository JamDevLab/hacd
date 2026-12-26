//! Browser login (HA's IndieAuth flow, docs/research/ha-protocol.md section 6): the user signs in
//! on HA's own page, a loopback listener receives the code, and a long-lived token replaces the
//! short-lived access token so the rest of the app needs no refresh logic.

use super::HaError;
use futures_util::stream::FuturesUnordered;
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

const WAIT_FOR_LOGIN: Duration = Duration::from_secs(300);
const STEP_TIMEOUT: Duration = Duration::from_secs(15);
/// Bounds the open sockets, not the wait: each one is dropped after `STEP_TIMEOUT`.
const MAX_CONNECTIONS: usize = 200;
const PAGE: &str = "<!doctype html><meta charset=utf-8><title>HA Companion</title><body style=\"font-family:sans-serif;margin:3em\"><h2>Signed in</h2>You can close this tab and go back to the app.";

pub fn client_id(port: u16) -> String {
    format!("http://127.0.0.1:{port}/")
}

pub fn authorize_url(base: &Url, port: u16, state: &str) -> Result<Url, HaError> {
    let mut url = base
        .join("auth/authorize")
        .map_err(|e| HaError::InvalidUrl(e.to_string()))?;
    url.query_pairs_mut()
        .append_pair("client_id", &client_id(port))
        .append_pair("redirect_uri", &format!("http://127.0.0.1:{port}/callback"))
        .append_pair("state", state);
    Ok(url)
}

/// The code from `GET /callback?code=..&state=.. HTTP/1.1`; `None` for any other request or a wrong state.
pub fn code_from_request(request: &str, state: &str) -> Option<String> {
    let target = request
        .lines()
        .next()?
        .strip_prefix("GET ")?
        .split(' ')
        .next()?;
    let url = Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != "/callback" {
        return None;
    }
    let get = |k: &str| {
        url.query_pairs()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.into_owned())
    };
    (get("state")? == state).then(|| get("code")).flatten()
}

/// Reads one request and answers it; the code if it was the browser with a valid one.
async fn answer(mut sock: TcpStream, state: &str) -> Option<String> {
    let mut buf = vec![0u8; 4096];
    let n = timeout(STEP_TIMEOUT, sock.read(&mut buf))
        .await
        .ok()?
        .ok()?;
    let code = code_from_request(&String::from_utf8_lossy(&buf[..n]), state);
    let (status, body) = if code.is_some() {
        ("200 OK", PAGE)
    } else {
        ("404 Not Found", "")
    };
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = sock.write_all(reply.as_bytes()).await;
    code
}

/// Waits for the browser to come back to `listener` with a valid code. Connections are read side by
/// side, so a silent stranger cannot hold up the browser.
pub async fn wait_for_code(listener: TcpListener, state: &str) -> Result<String, HaError> {
    let wait = async {
        let mut open = FuturesUnordered::new();
        loop {
            tokio::select! {
                accepted = listener.accept(), if open.len() < MAX_CONNECTIONS => {
                    open.push(answer(accepted.ok()?.0, state));
                }
                Some(code) = open.next() => {
                    if code.is_some() {
                        return code;
                    }
                }
            }
        }
    };
    timeout(WAIT_FOR_LOGIN, wait)
        .await
        .ok()
        .flatten()
        .ok_or_else(|| HaError::InvalidResponse("login was not completed".into()))
}

/// Trades the code for a short-lived access token.
pub async fn exchange(base: &Url, port: u16, code: &str) -> Result<String, HaError> {
    super::guard::check(base).await?;
    let http = reqwest::Client::builder()
        .timeout(STEP_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|e| HaError::InvalidResponse(e.to_string()))?;
    let url = base
        .join("auth/token")
        .map_err(|e| HaError::InvalidUrl(e.to_string()))?;
    let resp = http
        .post(url)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("client_id", &client_id(port)),
        ])
        .send()
        .await
        .map_err(|e| HaError::InvalidResponse(e.to_string()))?;
    let status = resp.status().as_u16();
    if status != 200 {
        return Err(HaError::UnexpectedStatus { status });
    }
    let body: Value = super::client::read_json(resp, 64 * 1024).await?;
    body["access_token"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| HaError::InvalidResponse("no access_token".into()))
}

/// Creates a long-lived token (10 years) through the WebSocket API with the access token.
pub async fn long_lived_token(
    base: &Url,
    access_token: &str,
    name: &str,
) -> Result<String, HaError> {
    super::guard::check(base).await?;
    let bad = |m: &str| HaError::InvalidResponse(m.to_owned());
    let url = super::ws::websocket_url(base);
    let connecting = tokio_tungstenite::connect_async_with_config(
        url.as_str(),
        Some(super::ws_client::ws_config()),
        false,
    );
    let (stream, _) = timeout(STEP_TIMEOUT, connecting)
        .await
        .map_err(|_| bad("connect timed out"))?
        .map_err(|e| bad(&e.to_string()))?;
    let (mut write, mut read) = stream.split();
    let mut next = async || -> Result<Value, HaError> {
        loop {
            match timeout(STEP_TIMEOUT, read.next()).await {
                Ok(Some(Ok(Message::Text(t)))) => {
                    return serde_json::from_str(t.as_str()).map_err(|e| bad(&e.to_string()));
                }
                Ok(Some(Ok(_))) => continue,
                _ => return Err(bad("connection closed")),
            }
        }
    };
    let mut send = async |v: Value| {
        write
            .send(Message::text(v.to_string()))
            .await
            .map_err(|e| bad(&e.to_string()))
    };
    if next().await?["type"] != "auth_required" {
        return Err(bad("no auth_required"));
    }
    send(json!({ "type": "auth", "access_token": access_token })).await?;
    if next().await?["type"] != "auth_ok" {
        return Err(HaError::Unauthorized);
    }
    send(json!({ "id": 1, "type": "auth/long_lived_access_token", "client_name": name, "lifespan": 3650 })).await?;
    let answer = next().await?;
    match answer["result"]
        .as_str()
        .filter(|_| answer["success"] == true)
    {
        Some(token) => Ok(token.to_owned()),
        None => Err(bad(&format!(
            "HA did not create a token: {}",
            answer["error"]["message"]
                .as_str()
                .unwrap_or("no reason given")
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authorize_url_carries_loopback_client_and_state() {
        let base = Url::parse("http://ha.local:8123/").unwrap();
        let u = authorize_url(&base, 4321, "s1").unwrap().to_string();
        assert!(u.starts_with("http://ha.local:8123/auth/authorize?"));
        assert!(u.contains("client_id=http%3A%2F%2F127.0.0.1%3A4321%2F"));
        assert!(u.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A4321%2Fcallback"));
        assert!(u.contains("state=s1"));
    }

    #[test]
    fn callback_needs_path_state_and_code() {
        let ok = "GET /callback?code=abc&state=s1 HTTP/1.1\r\nHost: x\r\n\r\n";
        assert_eq!(code_from_request(ok, "s1").as_deref(), Some("abc"));
        assert_eq!(code_from_request(ok, "other"), None);
        assert_eq!(
            code_from_request("GET /favicon.ico HTTP/1.1\r\n", "s1"),
            None
        );
        assert_eq!(
            code_from_request("GET /callback?state=s1 HTTP/1.1\r\n", "s1"),
            None
        );
        assert_eq!(
            code_from_request("POST /callback?code=a&state=s1 HTTP/1.1\r\n", "s1"),
            None
        );
    }

    #[tokio::test]
    async fn listener_ignores_strangers_and_returns_the_code() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let task = tokio::spawn(wait_for_code(listener, "st"));
        // Connects first and stays silent.
        let _silent = tokio::net::TcpStream::connect(("127.0.0.1", port))
            .await
            .unwrap();
        for path in [
            "/favicon.ico",
            "/callback?code=zzz&state=wrong",
            "/callback?code=good&state=st",
        ] {
            let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port))
                .await
                .unwrap();
            s.write_all(format!("GET {path} HTTP/1.1\r\n\r\n").as_bytes())
                .await
                .unwrap();
            let mut out = String::new();
            let _ = s.read_to_string(&mut out).await;
        }
        assert_eq!(task.await.unwrap().unwrap(), "good");
    }
}
