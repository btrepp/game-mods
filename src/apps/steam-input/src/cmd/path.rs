//! `steam-input path APPID [--controller N]`: the file behind the game's
//! current (autosave) layout, to write a new layout into before `reload`.

use crate::app_id::AppId;
use crate::args::Args;
use crate::js::current::config_for;
use crate::layout::{autosave_path, selected_url};
use crate::lookup::positional;
use crate::options::{controller, endpoint};
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    let app: AppId = positional(a, 0, "app id")?.parse()?;
    let current = steam::run(&endpoint(a)?, &config_for(app, controller(a)?))?;
    say!("{}", autosave_path(&selected_url(&current)?)?);
    Ok(())
}
