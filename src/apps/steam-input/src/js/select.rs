//! Make a layout the selected one for a game on a controller, live.

use super::literal::string;
use crate::app_id::AppId;
use crate::config_url::ConfigUrl;
use crate::controller::ControllerIndex;

/// Mirrors Steam's own UI (`SetActiveConfigForApp(app, controller, url, false)`).
pub fn select(app: AppId, controller: ControllerIndex, url: &ConfigUrl) -> String {
    format!(
        "SteamClient.Input.SetSelectedConfigForApp({app}, {c}, {u}, false)",
        c = controller.get(),
        u = string(url.as_str())
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_the_url() -> anyhow::Result<()> {
        let url = ConfigUrl::new("template://controller_neptune_gamepad_joystick.vdf")?;
        let js = select(AppId::new(10)?, ControllerIndex::new(0), &url);
        assert_eq!(
            js,
            r#"SteamClient.Input.SetSelectedConfigForApp(10, 0, "template://controller_neptune_gamepad_joystick.vdf", false)"#
        );
        Ok(())
    }
}
