//! `steam-input current APPID [--controller N]`: the layout a game uses now.

use crate::app_id::AppId;
use crate::args::Args;
use crate::js::current::config_for;
use crate::lookup::positional;
use crate::options::{controller, endpoint};
use crate::print::json;
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    let app: AppId = positional(a, 0, "app id")?.parse()?;
    json(&steam::run(
        &endpoint(a)?,
        &config_for(app, controller(a)?),
    )?)
}
