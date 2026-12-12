//! Make a layout the selected one for a game on a controller, live.

use super::literal::string;
use crate::app_id::AppId;
use crate::config_url::ConfigUrl;
use crate::controller::ControllerIndex;

/// Steam's `eSelectionType` for a layout the user picked: the value
/// `GetConfigForAppAndController` reports back for one. Without it the client
/// accepts the call and silently changes nothing (verified, Dec 2026 client).
const USER_SELECTED: u32 = 1;

/// Mirrors Steam's own UI: `SetSelectedConfigForApp(app, controller, url, false, type)`.
pub fn select(app: AppId, controller: ControllerIndex, url: &ConfigUrl) -> String {
    format!(
        "SteamClient.Input.SetSelectedConfigForApp({app}, {c}, {u}, false, {USER_SELECTED})",
        c = controller.get(),
        u = string(url.as_str())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_url_and_passes_the_selection_type() -> anyhow::Result<()> {
        let url = ConfigUrl::new("template://controller_neptune_gamepad_joystick.vdf")?;
        let js = select(AppId::new(10)?, ControllerIndex::new(1), &url);
        assert_eq!(
            js,
            r#"SteamClient.Input.SetSelectedConfigForApp(10, 1, "template://controller_neptune_gamepad_joystick.vdf", false, 1)"#
        );
        Ok(())
    }
}
