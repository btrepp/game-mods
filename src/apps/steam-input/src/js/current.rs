//! Read the layout currently selected for a game on a controller.

use crate::app_id::AppId;
use crate::controller::ControllerIndex;

/// `GetConfigForAppAndController` resolves to the loaded config; round-trip it
/// through JSON so only plain data comes back.
pub fn config_for(app: AppId, controller: ControllerIndex) -> String {
    format!(
        "SteamClient.Input.GetConfigForAppAndController({app}, {c}).then(x => JSON.parse(JSON.stringify(x ?? null)))",
        c = controller.get()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_app_and_controller() -> anyhow::Result<()> {
        let js = config_for(AppId::new(3_357_650)?, ControllerIndex::new(1));
        assert!(js.contains("GetConfigForAppAndController(3357650, 1)"));
        Ok(())
    }
}
