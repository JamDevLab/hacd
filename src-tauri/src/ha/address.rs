//! Which of the two addresses of the same Home Assistant to use: the first one whenever it
//! answers, the second one otherwise.

use super::HaError;
use super::client::HaClient;
use super::guard;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_secs(4);
const TRIES: u32 = 2;

/// Checks a second address: empty (none), or a valid URL on another origin than the first.
pub fn check_second(first: &str, second: &str) -> Result<String, String> {
    let second = second.trim();
    if second.is_empty() {
        return Ok(String::new());
    }
    let second_url = HaClient::new(second).map_err(|e| e.to_string())?;
    let first = HaClient::new(first).map_err(|e| e.to_string())?;
    if first.base_url().origin() == second_url.base_url().origin() {
        return Err("Both addresses are the same.".into());
    }
    Ok(second.to_string())
}

/// The address to use, or `None` when neither answers (then nothing changes).
pub async fn pick(first: &HaClient, second: &HaClient) -> Option<HaClient> {
    if guard::check(first.base_url()).await.is_ok() && answers(first).await {
        return Some(first.clone());
    }
    answers(second).await.then(|| second.clone())
}

/// Asks for a public file that only names the app, so no secret goes to an unknown device that
/// happens to have the same local address in another network.
/// shortcut: a device that imitates Home Assistant passes this; `guard` and https rule that out.
async fn answers(client: &HaClient) -> bool {
    for _ in 0..TRIES {
        if matches!(client.is_home_assistant(TIMEOUT).await, Ok(true)) {
            return true;
        }
    }
    false
}

impl HaClient {
    async fn is_home_assistant(&self, timeout: Duration) -> Result<bool, HaError> {
        let body = self.public_json("manifest.json", timeout).await?;
        Ok(body["name"] == "Home Assistant")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Answers every request with this manifest name.
    async fn server(name: &'static str) -> HaClient {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            while let Ok((mut s, _)) = listener.accept().await {
                let mut buf = [0; 1024];
                let n = s.read(&mut buf).await.unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]).to_lowercase();
                assert!(!head.contains("authorization"), "no secret in the check");
                let body = format!(r#"{{"name":"{name}"}}"#);
                let _ = s
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await;
            }
        });
        HaClient::new(&url).unwrap()
    }

    #[tokio::test]
    async fn prefers_the_first_and_falls_back_to_the_second() {
        let (a, b) = (
            server("Home Assistant").await,
            server("Home Assistant").await,
        );
        let (other, gone) = (
            server("Router").await,
            HaClient::new("http://127.0.0.1:1").unwrap(),
        );
        let url = |c: Option<HaClient>| c.map(|c| c.base_url().to_string());
        assert_eq!(url(pick(&a, &b).await), Some(a.base_url().to_string()));
        assert_eq!(url(pick(&gone, &b).await), Some(b.base_url().to_string()));
        assert_eq!(url(pick(&other, &b).await), Some(b.base_url().to_string()));
        assert_eq!(url(pick(&gone, &other).await), None);
    }

    #[test]
    fn second_address_is_checked() {
        let first = "http://ha.local:8123";
        assert_eq!(check_second(first, "  ").unwrap(), "");
        assert_eq!(
            check_second(first, " https://ha.example.org ").unwrap(),
            "https://ha.example.org"
        );
        assert!(check_second(first, "http://ha.local:8123/").is_err());
        assert!(check_second(first, "ftp://ha.example.org").is_err());
        assert!(check_second(first, "https://me:pw@ha.example.org").is_err());
    }
}
