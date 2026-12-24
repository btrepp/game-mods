//! What a package is (`modset.toml`): data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::choice::Choices;
use crate::digest::Digest;
use crate::git_folder::GitFolder;
use crate::git_object::ObjectId;
use crate::link::Link;
use crate::lock::Locked;
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::settings::{Asked, SettingsFile};
use crate::written::Written;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub const FILE: &str = "modset.toml";

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Written")]
pub struct Manifest {
    pub description: String,
    /// Missing from a mod loader that works with several.
    pub game: Option<Game>,
    /// Each with the values to set in its files.
    pub requires: BTreeMap<PackageId, Asked>,
    /// What it has for which builds of the game. Only empty for a game.
    pub platforms: BTreeMap<Platform, Variant>,
    /// Changes to the packages it brings in. Only for a set, and only the one that's applied has
    /// a say.
    pub overrides: Choices,
    /// Its settings files, by a name that other packages can use.
    pub settings: BTreeMap<String, SettingsFile>,
    /// Values for those, unless something that requires this says otherwise.
    pub values: Asked,
    /// Values for the game's files.
    pub game_values: Asked,
}

/// What it says about a game, if it's a game's own package.
pub fn game_facts(manifest: &Manifest) -> Option<&GameFacts> {
    match &manifest.game {
        Some(Game::Is(facts)) => Some(facts),
        Some(Game::For(_)) | None => None,
    }
}

/// What a package has for one build of the game.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    /// Someone else's archive that the files are in, if they're not in the package itself.
    pub source: Option<Source>,
    /// Path in the package → where it goes; folders bring everything in them.
    #[serde(default)]
    pub files: BTreeMap<RelPath, RelPath>,
    /// A file that this or another package installs → the patch for it, in the package itself.
    #[serde(default)]
    pub patches: BTreeMap<RelPath, RelPath>,
    #[serde(default)]
    pub launch: Launch,
}

/// What Steam's launch option has to do.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Launch {
    /// Starts the game, which is `%command%`.
    pub command: Option<String>,
}

/// Written `game = "github:…"` in a mod, and as a table in the game's own package.
#[derive(Clone, Debug, Deserialize)]
#[serde(
    untagged,
    expecting = "expected the game's package, or a table with steam and exe-dir if this is it"
)]
pub enum Game {
    For(PackageId),
    Is(GameFacts),
}

/// What mods need to know about a game.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct GameFacts {
    pub steam: Option<AppId>,
    /// The folder with the game's program, which `%EXE_DIR%` stands for in every package.
    pub exe_dir: Option<RelPath>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "WrittenSource")]
pub struct Source {
    pub place: SourcePlace,
    pub sha256: Digest,
}

#[derive(Clone, Debug)]
pub enum SourcePlace {
    /// The archive itself.
    Url(Link),
    /// Where the player can get it, if it can't be linked to.
    Page(Link),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenSource {
    url: Option<Link>,
    page: Option<Link>,
    sha256: Digest,
}

impl TryFrom<WrittenSource> for Source {
    type Error = anyhow::Error;
    fn try_from(written: WrittenSource) -> Result<Self> {
        let place = match (written.url, written.page) {
            (Some(url), None) => SourcePlace::Url(url),
            (None, Some(page)) => SourcePlace::Page(page),
            (Some(_), Some(_)) | (None, None) => {
                bail!("a source has either a url, or a page if it can't be linked to")
            }
        };
        Ok(Self {
            place,
            sha256: written.sha256,
        })
    }
}

#[derive(Clone, Debug)]
pub enum Origin {
    Download {
        locked: Box<Locked>,
        files: OwnFiles,
    },
    /// A folder.
    Local(PathBuf),
}

/// Where a downloaded package's own files are.
#[derive(Clone, Debug)]
pub enum OwnFiles {
    /// It's only a `modset.toml`.
    Nowhere,
    Archive(OwnArchive),
    /// Next to its `modset.toml`, in that commit.
    Git(GitFolder, ObjectId),
}

/// The archive that a package came in.
#[derive(Clone, Debug)]
pub struct OwnArchive {
    /// The folder in it that has the manifest.
    pub root: RelPath,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
}
