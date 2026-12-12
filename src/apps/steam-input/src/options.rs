//! Flags shared by every subcommand.

use crate::args::Args;
use crate::controller::ControllerIndex;
use crate::endpoint::{Endpoint, default_endpoint};
use crate::lookup::{flag, parsed_or};
use anyhow::Result;

/// `--cdp host:port` (default 127.0.0.1:8080).
pub fn endpoint(a: &Args) -> Result<Endpoint> {
    flag(a, "--cdp").map_or_else(default_endpoint, str::parse)
}

/// `--controller N` (default 0, the first controller).
pub fn controller(a: &Args) -> Result<ControllerIndex> {
    parsed_or(a, "--controller", ControllerIndex::default())
}
