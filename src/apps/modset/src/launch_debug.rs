//! Launch options through the running Steam's debug interface, if the player has turned it on.

use crate::app_id::AppId;
use anyhow::{Context, Result};
use steam_input::endpoint::default_endpoint;
use steam_input::steam;

/// Reads the option once Steam has the app's details.
pub fn read(app: AppId) -> Result<String> {
    let value = steam::run(&default_endpoint()?, &details_js(app, "true"))?;
    Ok(value
        .as_str()
        .context("Steam gave no launch option")?
        .to_owned())
}

/// Sets the option and waits until Steam says it has it.
pub fn write(app: AppId, option: &str) -> Result<()> {
    let text = serde_json::to_string(option)?; // a JSON string is a JS one
    let wait = details_js(app, &format!("now === {text}"));
    let js = format!(
        "(SteamClient.Apps.SetAppLaunchOptions({}, {text}), {wait})",
        app.0
    );
    steam::run(&default_endpoint()?, &js)?;
    Ok(())
}

/// A promise of the launch option, `now`, as soon as `done` holds.
fn details_js(app: AppId, done: &str) -> String {
    format!(
        "new Promise((ok, no) => {{
            const late = setTimeout(() => {{ stop(); no(new Error('no answer from Steam')) }}, 5000);
            const watch = SteamClient.Apps.RegisterForAppDetails({}, d => {{
                const now = d?.strLaunchOptions;
                if (typeof now === 'string' && ({done})) {{ clearTimeout(late); setTimeout(stop, 0); ok(now) }}
            }});
            const stop = () => watch.unregister();
        }})",
        app.0
    )
}
