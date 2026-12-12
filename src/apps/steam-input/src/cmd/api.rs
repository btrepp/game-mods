//! `steam-input api`: the `SteamClient.Input` functions this Steam build has.

use crate::args::Args;
use crate::js::api::input_functions;
use crate::options::endpoint;
use crate::print::json;
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    json(&steam::run(&endpoint(a)?, &input_functions())?)
}
