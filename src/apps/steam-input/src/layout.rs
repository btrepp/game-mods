//! Reading the layout `GetConfigForAppAndController` reports.

use crate::config_url::ConfigUrl;
use anyhow::{Result, anyhow, bail};
use serde_json::Value;

/// The URL of the layout currently selected (Steam reports none while the
/// controller sleeps or isn't the one asked about).
pub fn selected_url(current: &Value) -> Result<ConfigUrl> {
    if current.get("bConfigurationEnabled") != Some(&Value::Bool(true)) {
        bail!("no layout for this controller (asleep, or try another --controller)");
    }
    let url = current.get("URL").and_then(Value::as_str);
    ConfigUrl::new(url.ok_or_else(|| anyhow!("layout has no URL"))?)
}

/// The file behind an `autosave://` layout: the one Steam re-reads on reload.
pub fn autosave_path(url: &ConfigUrl) -> Result<&str> {
    url.as_str().strip_prefix("autosave://").ok_or_else(|| {
        anyhow!(
            "{} is not an autosave layout; edit it once in Steam to make one",
            url.as_str()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_selected_url() -> Result<()> {
        let v = json!({"bConfigurationEnabled": true, "URL": "autosave:///home/deck/x/1.vdf"});
        let url = selected_url(&v)?;
        assert_eq!(autosave_path(&url)?, "/home/deck/x/1.vdf");
        Ok(())
    }

    #[test]
    fn no_layout_while_disabled() {
        let v = json!({"bConfigurationEnabled": false, "unControllerIndex": 0});
        assert!(selected_url(&v).is_err());
    }

    #[test]
    fn templates_have_no_file() -> Result<()> {
        let url = ConfigUrl::new("template://controller_neptune_gamepad_joystick.vdf")?;
        assert!(autosave_path(&url).is_err());
        Ok(())
    }
}
