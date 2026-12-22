//! Text to speech through HA's REST API; works without the hacd integration.

use super::HaError;
use super::client::HaClient;
use super::entities::Entity;
use serde_json::json;

/// HA's own choice: Home Assistant Cloud first, else the first engine.
pub fn default_engine(entities: &[Entity]) -> Option<String> {
    let mut engines = entities.iter().filter(|e| e.domain == "tts");
    let first = engines.clone().next();
    engines
        .find(|e| e.entity_id == "tts.home_assistant_cloud")
        .or(first)
        .map(|e| e.entity_id.clone())
}

/// Has HA prepare speech for `text` and returns the path of the audio file.
pub async fn speech_path(
    client: &HaClient,
    token: &str,
    engine: &str,
    text: &str,
    language: Option<&str>,
) -> Result<String, HaError> {
    let mut body = json!({ "engine_id": engine, "message": text });
    if let Some(language) = language {
        body["language"] = language.into();
    }
    let answer = client.post_json(token, "api/tts_get_url", &body).await?;
    answer["path"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| HaError::InvalidResponse("no path for the speech file".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    fn e(id: &str) -> Entity {
        Entity {
            entity_id: id.into(),
            domain: id.split('.').next().unwrap().into(),
            state: "on".into(),
            name: id.into(),
            icon: None,
            attrs: Default::default(),
            updated: None,
        }
    }

    #[test]
    fn cloud_wins_else_the_first_engine() {
        let mut list = vec![e("light.a"), e("tts.piper"), e("tts.google")];
        assert_eq!(default_engine(&list).as_deref(), Some("tts.piper"));
        list.push(e("tts.home_assistant_cloud"));
        assert_eq!(
            default_engine(&list).as_deref(),
            Some("tts.home_assistant_cloud")
        );
        assert_eq!(default_engine(&[e("light.a")]), None);
    }

    #[tokio::test]
    async fn asks_ha_for_the_speech_file() {
        let server = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", server.local_addr().unwrap());
        let seen = tokio::spawn(async move {
            let (mut s, _) = server.accept().await.unwrap();
            let mut req = String::new();
            let mut buf = [0; 2048];
            while !req.ends_with('}') {
                let n = s.read(&mut buf).await.unwrap();
                assert!(n > 0, "incomplete request");
                req.push_str(std::str::from_utf8(&buf[..n]).unwrap());
            }
            let body = r#"{"url":"http://x/api/tts_proxy/a.mp3","path":"/api/tts_proxy/a.mp3"}"#;
            let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length";
            s.write_all(format!("{head}: {}\r\n\r\n{body}", body.len()).as_bytes())
                .await
                .unwrap();
            req
        });
        let client = HaClient::new(&base).unwrap();
        let path = speech_path(&client, "tok", "tts.piper", "Hallo", Some("de"))
            .await
            .unwrap();
        assert_eq!(path, "/api/tts_proxy/a.mp3");
        let req = seen.await.unwrap();
        assert!(req.starts_with("POST /api/tts_get_url "), "{req}");
        assert!(req.to_lowercase().contains("authorization: bearer tok"));
        let body: serde_json::Value =
            serde_json::from_str(req.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        assert_eq!(
            body,
            json!({"engine_id": "tts.piper", "message": "Hallo", "language": "de"})
        );
    }
}
