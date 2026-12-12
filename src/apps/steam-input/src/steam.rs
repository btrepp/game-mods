//! Run one JS expression in the Steam client: find its context, evaluate there.

use crate::cdp::{fetch, pick, session};
use crate::endpoint::Endpoint;
use anyhow::Result;
use serde_json::Value;

pub fn run(at: &Endpoint, expression: &str) -> Result<Value> {
    let targets = fetch::targets(at)?;
    let ws = pick::ws_url_for(&targets, pick::STEAM_CONTEXT)?;
    session::eval(at, &ws, expression)
}
