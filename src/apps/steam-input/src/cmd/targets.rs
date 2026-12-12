//! `steam-input targets`: what CEF exposes (is remote debugging on?).

use crate::args::Args;
use crate::cdp::fetch;
use crate::options::endpoint;
use anyhow::Result;

pub fn run(a: &Args) -> Result<()> {
    for t in fetch::targets(&endpoint(a)?)? {
        say!("{}\t{}\t{}", t.kind, t.title, t.url);
    }
    Ok(())
}
