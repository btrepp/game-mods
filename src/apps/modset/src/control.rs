//! How modset does things, where that's for the player to choose.

use serde::Deserialize;

/// How it sees to Steam launch options.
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

/// Where the mods' files go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Files {
    /// In a folder of modset's, layered over the game's while it runs. Copied where that isn't possible.
    #[default]
    Overlay,
    /// Into the game's folder.
    Copy,
}
