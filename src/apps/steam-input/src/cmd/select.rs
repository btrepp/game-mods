//! `steam-input select APPID URL [--controller N]`: switch a game's layout live.

use crate::app_id::AppId;
use crate::args::Args;
use crate::config_url::ConfigUrl;
use crate::js::select::select;
use crate::lookup::positional;
use crate::options::{controller, endpoint};
use crate::print::json;
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    let app: AppId = positional(a, 0, "app id")?.parse()?;
    let url = ConfigUrl::new(positional(a, 1, "layout url")?)?;
    json(&steam::run(
        &endpoint(a)?,
        &select(app, controller(a)?, &url),
    )?)
}
