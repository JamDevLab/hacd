//! Assist over the webhook command `conversation_process`: one sentence in, one answer out.

use super::HaError;
use serde::Serialize;
use serde_json::{Value, json};

pub const MAX_TEXT: usize = 1000;

#[derive(Debug, Serialize, PartialEq)]
pub struct Answer {
    pub text: String,
    /// HA did not understand or could not do it.
    pub failed: bool,
    /// Sent back with the next sentence, so HA knows the context.
    pub conversation_id: Option<String>,
}

pub fn body(text: &str, language: &str, conversation_id: Option<&str>) -> Value {
    let mut data = json!({ "text": text, "language": language });
    if let Some(id) = conversation_id {
        data["conversation_id"] = json!(id);
    }
    json!({ "type": "conversation_process", "data": data })
}

pub fn parse(result: &Value) -> Result<Answer, HaError> {
    let response = &result["response"];
    let kind = response["response_type"]
        .as_str()
        .ok_or_else(|| HaError::InvalidResponse("no Assist answer".into()))?;
    let speech = response["speech"]["plain"]["speech"].as_str();
    Ok(Answer {
        text: speech.unwrap_or_default().trim().into(),
        failed: kind == "error",
        conversation_id: result["conversation_id"].as_str().map(Into::into),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_carries_the_conversation_only_when_known() {
        let first = body("Licht an", "de", None);
        assert_eq!(first["type"], "conversation_process");
        assert_eq!(first["data"], json!({"text": "Licht an", "language": "de"}));
        let next = body("und aus", "de", Some("c1"));
        assert_eq!(next["data"]["conversation_id"], "c1");
    }

    #[test]
    fn parses_answers_and_errors() {
        let mut v = json!({
            "response": {
                "response_type": "action_done", "language": "de", "data": {},
                "speech": {"plain": {"speech": "Eingeschaltet", "extra_data": null}},
            },
            "conversation_id": "c1", "continue_conversation": false,
        });
        let a = parse(&v).unwrap();
        assert_eq!((a.text.as_str(), a.failed), ("Eingeschaltet", false));
        assert_eq!(a.conversation_id.as_deref(), Some("c1"));
        v["response"]["response_type"] = json!("error");
        assert!(parse(&v).unwrap().failed);
        // An intent may answer without speech.
        v["response"]["speech"] = json!({});
        assert_eq!(parse(&v).unwrap().text, "");
        assert!(parse(&json!({})).is_err());
    }
}
