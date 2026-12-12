//! `steam-input reload APPID [--controller N]`: re-select the current layout so
//! Steam reloads it from disk (live, no restart).

use crate::app_id::AppId;
use crate::args::Args;
use crate::js::current::config_for;
use crate::js::select::select;
use crate::layout::selected_url;
use crate::lookup::positional;
use crate::options::{controller, endpoint};
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    let app: AppId = positional(a, 0, "app id")?.parse()?;
    let (at, pad) = (endpoint(a)?, controller(a)?);
    let url = selected_url(&steam::run(&at, &config_for(app, pad))?)?;
    steam::run(&at, &select(app, pad, &url))?;
    say!("reloaded {}", url.as_str());
    Ok(())
}
