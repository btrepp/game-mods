//! One debuggable page/context in a CEF instance, as `/json` lists it.

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Target {
    pub title: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub url: String,
    /// Absent when another debugger is already attached to this target.
    #[serde(rename = "webSocketDebuggerUrl")]
    pub ws_url: Option<String>,
}
