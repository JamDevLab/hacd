//! One spoken sentence through HA's preferred voice assistant (`assist_pipeline/run`, docs/research/ha-protocol.md
//! section 7). Uses its own connection, open only while the question runs.

use super::assist::{Answer, parse};
use super::ws::Incoming;
use super::ws_client::{self, SessionEnd};
use futures_util::{SinkExt, StreamExt};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use url::Url;

/// Recording, recognition and an action that HA waits for.
const TIMEOUT: Duration = Duration::from_secs(90);
const RUN_ID: u64 = 1;

pub struct Question {
    pub sample_rate: u32,
    /// 16-bit mono PCM; ends when the user stops talking.
    pub audio: mpsc::Receiver<Vec<u8>>,
    pub conversation_id: Option<String>,
    /// Have HA speak the answer.
    pub speak: bool,
}

#[derive(Debug, PartialEq)]
pub struct Reply {
    pub answer: Answer,
    /// Path or URL of the spoken answer, or why there is none.
    pub speech: Result<Option<String>, String>,
}

fn run_message(q: &Question) -> String {
    json!({
        "id": RUN_ID,
        "type": "assist_pipeline/run",
        "start_stage": "stt",
        "end_stage": if q.speak { "tts" } else { "intent" },
        "input": { "sample_rate": q.sample_rate },
        "conversation_id": q.conversation_id,
    })
    .to_string()
}

fn error(code: &Value, message: &Value) -> String {
    let text = |v: &Value| v.as_str().unwrap_or("unknown").to_string();
    format!("{}: {}", text(code), text(message))
}

/// Streams the recording and waits for the answer. `on_heard` gets the recognized sentence. Errors of HA start with
/// their code, such as `stt-no-text-recognized: ...`.
pub async fn ask(
    base: &Url,
    token: &str,
    question: Question,
    on_heard: impl Fn(String),
) -> Result<Reply, String> {
    timeout(TIMEOUT, session(base, token, question, on_heard))
        .await
        .unwrap_or_else(|_| Err("timeout: no answer from Home Assistant".into()))
}

async fn session(
    base: &Url,
    token: &str,
    mut q: Question,
    on_heard: impl Fn(String),
) -> Result<Reply, String> {
    const LOST: &str = "connection to Home Assistant lost";
    let stream = ws_client::connect(base, token).await.map_err(|e| match e {
        SessionEnd::Fatal(m) | SessionEnd::Retry(m) => m,
    })?;
    let (mut write, mut read) = stream.split();
    let sent = write.send(Message::text(run_message(&q))).await;
    sent.map_err(|_| LOST)?;

    // Known after `run-start`: every audio frame starts with it.
    let mut handler: Option<u8> = None;
    let mut listening = true;
    let mut any_audio = false;
    let (mut answer, mut speech) = (None, Ok(None));
    loop {
        tokio::select! {
            chunk = q.audio.recv(), if listening && handler.is_some() => {
                let mut frame = vec![handler.unwrap_or_default()];
                match chunk {
                    Some(pcm) => {
                        any_audio = true;
                        frame.extend(pcm);
                    }
                    None if !any_audio => return Err("no-audio: the microphone delivers no sound".into()),
                    // A frame without audio ends the sentence.
                    None => listening = false,
                }
                // On a lost connection the reader reports why, it may still hold an error from HA.
                if write.send(Message::binary(frame)).await.is_err() {
                    listening = false;
                }
            }
            msg = ws_client::next_msg(&mut read) => match msg.ok_or(LOST)? {
                Incoming::Result { success: false, error: e, .. } => {
                    let e = e.map(|e| format!("{}: {}", e.code, e.message));
                    return Err(e.unwrap_or_else(|| "unknown error".into()));
                }
                Incoming::Event { id: RUN_ID, event } => {
                    let data = &event["data"];
                    match event["type"].as_str().unwrap_or_default() {
                        "run-start" => {
                            let id = data["runner_data"]["stt_binary_handler_id"].as_u64();
                            let id = id.and_then(|id| u8::try_from(id).ok());
                            handler = Some(id.ok_or("Home Assistant takes no audio")?);
                        }
                        // HA heard the end of the sentence: close the microphone.
                        "stt-vad-end" => {
                            listening = false;
                            q.audio.close();
                        }
                        "stt-end" => {
                            listening = false;
                            q.audio.close();
                            let text = data["stt_output"]["text"].as_str().unwrap_or_default();
                            on_heard(text.trim().into());
                        }
                        "intent-end" => {
                            answer = Some(parse(&data["intent_output"]).map_err(|e| e.to_string())?);
                        }
                        "tts-end" => {
                            speech = Ok(data["tts_output"]["url"].as_str().map(String::from));
                        }
                        // The action may have run although speaking failed.
                        "error" if answer.is_none() => {
                            return Err(error(&data["code"], &data["message"]));
                        }
                        "error" => speech = Err(error(&data["code"], &data["message"])),
                        "run-end" => {
                            let answer = answer.ok_or("Home Assistant gave no answer")?;
                            return Ok(Reply { answer, speech });
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ha::ws_client::tests::{Ws, fake_ha, recv_json, send_json};
    use std::sync::{Arc, Mutex};

    async fn accept(ws: &mut Ws) -> Value {
        send_json(ws, json!({"type": "auth_required"})).await;
        assert_eq!(recv_json(ws).await["access_token"], "tok");
        send_json(ws, json!({"type": "auth_ok"})).await;
        recv_json(ws).await
    }

    async fn event(ws: &mut Ws, kind: &str, data: Value) {
        let event = json!({"type": kind, "data": data, "timestamp": "2026-12-23T10:00:00+00:00"});
        send_json(ws, json!({"id": 1, "type": "event", "event": event})).await;
    }

    async fn start(ws: &mut Ws) {
        send_json(
            ws,
            json!({"id": 1, "type": "result", "success": true, "result": null}),
        )
        .await;
        let runner = json!({"runner_data": {"stt_binary_handler_id": 7, "timeout": 300}});
        event(ws, "run-start", runner).await;
    }

    async fn frame(ws: &mut Ws) -> Vec<u8> {
        loop {
            if let Message::Binary(b) = ws.next().await.unwrap().unwrap() {
                return b.to_vec();
            }
        }
    }

    fn question(chunks: Vec<Vec<u8>>, speak: bool) -> Question {
        let (tx, audio) = mpsc::channel(10);
        for c in chunks {
            tx.try_send(c).unwrap();
        }
        Question {
            sample_rate: 16_000,
            audio,
            conversation_id: Some("c1".into()),
            speak,
        }
    }

    fn intent_output() -> Value {
        json!({"intent_output": {
            "response": {"response_type": "action_done", "language": "de", "data": {},
                         "speech": {"plain": {"speech": "Eingeschaltet", "extra_data": null}}},
            "conversation_id": "c2", "continue_conversation": false}})
    }

    #[tokio::test]
    async fn streams_the_recording_and_returns_answer_and_speech() {
        let url = fake_ha(|mut ws| async move {
            let run = accept(&mut ws).await;
            assert_eq!(run["type"], "assist_pipeline/run");
            assert_eq!(
                (&run["start_stage"], &run["end_stage"]),
                (&json!("stt"), &json!("tts"))
            );
            assert_eq!(run["input"], json!({"sample_rate": 16000}));
            assert_eq!(run["conversation_id"], "c1");
            start(&mut ws).await;
            assert_eq!(frame(&mut ws).await, [7, 1, 2]);
            assert_eq!(frame(&mut ws).await, [7, 3, 4]);
            assert_eq!(frame(&mut ws).await, [7], "end of the sentence");
            event(
                &mut ws,
                "stt-end",
                json!({"stt_output": {"text": " Licht an"}}),
            )
            .await;
            event(&mut ws, "intent-end", intent_output()).await;
            event(
                &mut ws,
                "tts-end",
                json!({"tts_output": {"url": "/api/tts_proxy/x.mp3"}}),
            )
            .await;
            event(&mut ws, "run-end", Value::Null).await;
        })
        .await;
        let heard = Arc::new(Mutex::new(String::new()));
        let h = heard.clone();
        let q = question(vec![vec![1, 2], vec![3, 4]], true);
        let reply = ask(&url, "tok", q, move |t| *h.lock().unwrap() = t)
            .await
            .unwrap();
        assert_eq!(*heard.lock().unwrap(), "Licht an");
        assert_eq!(reply.answer.text, "Eingeschaltet");
        assert_eq!(reply.answer.conversation_id.as_deref(), Some("c2"));
        assert_eq!(reply.speech, Ok(Some("/api/tts_proxy/x.mp3".into())));
    }

    #[tokio::test]
    async fn silence_detected_by_ha_closes_the_microphone() {
        let url = fake_ha(|mut ws| async move {
            assert_eq!(accept(&mut ws).await["end_stage"], "intent");
            start(&mut ws).await;
            frame(&mut ws).await;
            event(&mut ws, "stt-vad-end", json!({"timestamp": 900})).await;
            // HA goes on by itself; an end frame is not needed any more.
            event(
                &mut ws,
                "stt-end",
                json!({"stt_output": {"text": "Licht an"}}),
            )
            .await;
            event(&mut ws, "intent-end", intent_output()).await;
            event(&mut ws, "run-end", Value::Null).await;
        })
        .await;
        let (tx, audio) = mpsc::channel(10);
        tx.try_send(vec![1, 2]).unwrap();
        let q = Question {
            audio,
            ..question(vec![], false)
        };
        let reply = ask(&url, "tok", q, |_| {}).await.unwrap();
        assert_eq!(reply.speech, Ok(None));
        assert!(tx.is_closed(), "the recorder sees that nobody listens");
    }

    #[tokio::test]
    async fn errors_keep_their_code() {
        let url = fake_ha(|mut ws| async move {
            accept(&mut ws).await;
            let e = json!({"code": "stt-provider-missing", "message": "No provider"});
            send_json(
                &mut ws,
                json!({"id": 1, "type": "result", "success": false, "error": e}),
            )
            .await;
        })
        .await;
        let e = ask(&url, "tok", question(vec![], false), |_| {}).await;
        assert!(e.unwrap_err().starts_with("stt-provider-missing: "));

        let url = fake_ha(|mut ws| async move {
            accept(&mut ws).await;
            start(&mut ws).await;
            let e = json!({"code": "stt-no-text-recognized", "message": "No text recognized"});
            event(&mut ws, "error", e).await;
            event(&mut ws, "run-end", Value::Null).await;
            while let Some(Ok(_)) = ws.next().await {}
        })
        .await;
        let q = question(vec![vec![0, 0]], false);
        let e = ask(&url, "tok", q, |_| {}).await;
        assert!(e.unwrap_err().starts_with("stt-no-text-recognized: "));
    }

    #[tokio::test]
    async fn failed_speech_keeps_the_answer() {
        let url = fake_ha(|mut ws| async move {
            accept(&mut ws).await;
            start(&mut ws).await;
            frame(&mut ws).await;
            event(&mut ws, "intent-end", intent_output()).await;
            let e = json!({"code": "tts-failed", "message": "Engine down"});
            event(&mut ws, "error", e).await;
            event(&mut ws, "run-end", Value::Null).await;
            while let Some(Ok(_)) = ws.next().await {}
        })
        .await;
        let q = question(vec![vec![0, 0]], true);
        let reply = ask(&url, "tok", q, |_| {}).await.unwrap();
        assert_eq!(reply.answer.text, "Eingeschaltet");
        assert_eq!(reply.speech, Err("tts-failed: Engine down".into()));
    }

    #[tokio::test]
    async fn a_dead_microphone_is_reported() {
        let url = fake_ha(|mut ws| async move {
            accept(&mut ws).await;
            start(&mut ws).await;
            let _ = ws.next().await;
        })
        .await;
        let e = ask(&url, "tok", question(vec![], false), |_| {}).await;
        assert!(e.unwrap_err().starts_with("no-audio: "));
    }
}
