//! Interpret a CDP message as the reply to our `Runtime.evaluate`.

use anyhow::{Result, anyhow};
use serde_json::Value;

/// `None` if the message isn't the reply to `id` (events, other replies);
/// otherwise the evaluated value or the JS exception / protocol error.
pub fn evaluate_reply(id: u64, text: &str) -> Option<Result<Value>> {
    let msg: Value = serde_json::from_str(text).ok()?;
    (msg.get("id")?.as_u64()? == id).then(|| outcome(&msg))
}

fn outcome(msg: &Value) -> Result<Value> {
    if let Some(err) = msg.get("error") {
        return Err(anyhow!("CDP error: {err}"));
    }
    if let Some(ex) = msg.pointer("/result/exceptionDetails") {
        let text = ex
            .pointer("/exception/description")
            .or_else(|| ex.get("text"));
        return Err(anyhow!("JS exception: {}", text.unwrap_or(ex)));
    }
    Ok(msg
        .pointer("/result/result/value")
        .cloned()
        .unwrap_or(Value::Null))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn value_for_our_id() -> Result<()> {
        let r = evaluate_reply(
            1,
            r#"{"id":1,"result":{"result":{"type":"number","value":2}}}"#,
        );
        assert_eq!(r.transpose()?, Some(json!(2)));
        Ok(())
    }

    #[test]
    fn undefined_is_null() -> Result<()> {
        let r = evaluate_reply(1, r#"{"id":1,"result":{"result":{"type":"undefined"}}}"#);
        assert_eq!(r.transpose()?, Some(Value::Null));
        Ok(())
    }

    #[test]
    fn ignores_events_and_other_ids() {
        assert!(evaluate_reply(1, r#"{"method":"Runtime.consoleAPICalled"}"#).is_none());
        assert!(evaluate_reply(1, r#"{"id":2,"result":{}}"#).is_none());
        assert!(evaluate_reply(1, "not json").is_none());
    }

    #[test]
    fn surfaces_exceptions() {
        let r = evaluate_reply(
            1,
            r#"{"id":1,"result":{"result":{},"exceptionDetails":{"exception":{"description":"ReferenceError: x"}}}}"#,
        );
        assert!(matches!(r, Some(Err(e)) if e.to_string().contains("ReferenceError")));
    }
}
