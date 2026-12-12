//! Choose the target that holds the Steam client's `SteamClient` API.

use super::target::Target;
use anyhow::{Result, anyhow};

/// The Steam client's main JS context (where Decky also injects).
pub const STEAM_CONTEXT: &str = "SharedJSContext";

/// The named target's websocket URL, or an error listing what's there.
pub fn ws_url_for(targets: &[Target], title: &str) -> Result<String> {
    targets
        .iter()
        .find(|t| t.title == title)
        .ok_or_else(|| anyhow!("no {title} target; have: {}", titles(targets)))?
        .ws_url
        .clone()
        .ok_or_else(|| anyhow!("{title} has no websocket (another debugger attached?)"))
}

fn titles(targets: &[Target]) -> String {
    targets
        .iter()
        .map(|t| t.title.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(title: &str, ws: Option<&str>) -> Target {
        Target {
            title: title.into(),
            kind: "page".into(),
            url: String::new(),
            ws_url: ws.map(Into::into),
        }
    }

    #[test]
    fn finds_by_title() -> Result<()> {
        let t = [target("a", None), target(STEAM_CONTEXT, Some("ws://x"))];
        assert_eq!(ws_url_for(&t, STEAM_CONTEXT)?, "ws://x");
        Ok(())
    }

    #[test]
    fn explains_misses() {
        let t = [target("a", None), target(STEAM_CONTEXT, None)];
        assert!(ws_url_for(&t, "nope").is_err());
        assert!(ws_url_for(&t, STEAM_CONTEXT).is_err());
    }
}
