//! Parse the body of `GET /json` (the target list).

use super::target::Target;
use anyhow::{Context, Result};

pub fn parse_targets(body: &str) -> Result<Vec<Target>> {
    serde_json::from_str(body).context("CEF /json target list")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = r#"[
      {"title":"SharedJSContext","type":"page","url":"https://steamloopback.host/index.html",
       "webSocketDebuggerUrl":"ws://127.0.0.1:8080/devtools/page/AB"},
      {"title":"Steam Big Picture Mode","type":"page","url":"about:blank"}
    ]"#;

    #[test]
    fn parses_cef_target_list() -> Result<()> {
        let t = parse_targets(BODY)?;
        assert_eq!(t.len(), 2);
        assert_eq!(t.first().map(|x| x.title.as_str()), Some("SharedJSContext"));
        assert_eq!(t.get(1).and_then(|x| x.ws_url.clone()), None);
        Ok(())
    }
}
