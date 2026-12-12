//! `steam-input eval JS`: evaluate any expression in the Steam client (for exploring).

use crate::args::Args;
use crate::lookup::positional;
use crate::options::endpoint;
use crate::print::json;
use crate::steam;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    json(&steam::run(
        &endpoint(a)?,
        positional(a, 0, "JS expression")?,
    )?)
}
