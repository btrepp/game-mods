//! Output: pretty JSON on stdout.

use anyhow::Result;
use serde_json::Value;

pub fn json(v: &Value) -> Result<()> {
    say!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}
