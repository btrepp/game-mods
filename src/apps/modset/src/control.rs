//! How modset sees to Steam launch options, which is for the player to choose.

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Control {
    /// Ask whether to restart Steam, each time there's something to change.
    #[default]
    Ask,
    /// Close Steam, edit its file and start it again, without asking.
    Restart,
    /// Only say what to put in Steam.
    Paste,
    /// Through the running Steam's debug interface.
    Debug,
}
