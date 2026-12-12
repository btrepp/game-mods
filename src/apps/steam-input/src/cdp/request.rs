//! Build a `Runtime.evaluate` request.

use serde_json::json;

/// Evaluate `expression`, awaiting a returned promise and returning the value as JSON.
pub fn evaluate(id: u64, expression: &str) -> String {
    json!({
        "id": id,
        "method": "Runtime.evaluate",
        "params": { "expression": expression, "awaitPromise": true, "returnByValue": true }
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn builds_evaluate() -> anyhow::Result<()> {
        let v: Value = serde_json::from_str(&evaluate(7, "1+1"))?;
        assert_eq!(v.get("id"), Some(&json!(7)));
        assert_eq!(v.pointer("/params/expression"), Some(&json!("1+1")));
        assert_eq!(v.pointer("/params/awaitPromise"), Some(&json!(true)));
        Ok(())
    }
}
