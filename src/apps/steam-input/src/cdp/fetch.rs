//! Effect edge: HTTP GET of the target list.

use super::target::Target;
use super::targets::parse_targets;
use crate::endpoint::Endpoint;
use anyhow::{Context, Result};
use std::time::Duration;

/// Steam's interface can hang, and still take connections.
const TIMEOUT: Duration = Duration::from_secs(10);

pub fn targets(at: &Endpoint) -> Result<Vec<Target>> {
    let url = format!("http://{at}/json");
    let body = ureq::get(&url)
        .timeout(TIMEOUT)
        .call()
        .with_context(|| format!("{url} (is Steam running with CEF remote debugging enabled?)"))?
        .into_string()?;
    parse_targets(&body)
}
