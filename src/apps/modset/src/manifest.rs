//! What a package is: data only, nothing in it runs at install time.

use crate::app_id::AppId;
use crate::choice::Choices;
use crate::definition::Definition;
use crate::digest::Digest;
use crate::git_folder::GitFolder;
use crate::git_object::ObjectId;
use crate::link::Link;
use crate::lock::Locked;
use crate::nexus_file::{self, NexusFile};
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::settings::{Asked, SettingsFile};
use crate::tag::Tag;
use crate::takes::{Input, Takes};
use crate::unpack::Archive;
use crate::written::Written;
use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "Written")]
pub struct Manifest {
    pub description: String,
    /// What to group it by.
    pub tags: Vec<Tag>,
    /// Missing from a mod loader that works with several.
    pub game: Option<Game>,
    /// Each with the values to set in its files.
    pub requires: BTreeMap<PackageId, Asked>,
    /// The folders that some of those go in, from the one that this is in.
    pub places: BTreeMap<PackageId, RelPath>,
    /// What folder it has to be put in, if it can't tell and whatever requires it has to say.
    pub place: Option<Input>,
    /// The program in it that edits files for other packages, if it's a tool.
    pub tool: Option<Program>,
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

#[derive(Clone, Debug)]
pub struct Program {
    /// Its WebAssembly.
    pub path: RelPath,
    pub takes: Takes,
}

/// What it says about a game, if it's a game's own package.
pub fn game_facts(manifest: &Manifest) -> Option<&GameFacts> {
    match &manifest.game {
        Some(Game::Is(facts)) => Some(facts),
        Some(Game::For(_) | Game::Beside) | None => None,
    }
}

/// What a package has for one build of the game.
#[derive(Clone, Debug, Default)]
pub struct Variant {
    /// Someone else's archive that the files are in, if they're not in the package itself.
    pub source: Option<Source>,
    /// Path in the package → where it goes; folders bring everything in them.
    pub files: BTreeMap<RelPath, RelPath>,
    /// In the order they're made.
    pub edits: Vec<Edit>,
    /// The game's own files or folders that have to be out of the way.
    pub hide: BTreeSet<RelPath>,
    pub launch: Launch,
}

/// A change to a file that this or another package installs.
#[derive(Clone, Debug)]
pub struct Edit {
    pub file: RelPath,
    /// The package that makes it, which this one requires.
    pub tool: PackageId,
    /// Values for the tool, by name.
    pub args: BTreeMap<String, serde_json::Value>,
    /// Files for the tool, by name, in the package that wants the edit.
    pub with: BTreeMap<String, RelPath>,
}

/// What Steam's launch option has to do.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Launch {
    /// Starts the game, which is `%command%`.
    pub command: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(try_from = "String")]
pub enum Game {
    /// A mod for the game that this package describes.
    For(PackageId),
    /// A mod for the game in the `game.toml` next to it.
    Beside,
    /// The game's own package.
    Is(GameFacts),
}

/// What mods need to know about a game.
#[derive(Clone, Debug)]
pub struct GameFacts {
    pub steam: Option<AppId>,
    /// What it's called, if it has any.
    pub anti_cheat: Option<String>,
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
    /// The same, for one on Nexus.
    Nexus(NexusFile),
}

/// The page that the player has to get it from, if they have to.
pub fn page(place: &SourcePlace) -> Result<Option<Link>> {
    match place {
        SourcePlace::Url(_) => Ok(None),
        SourcePlace::Page(page) => Ok(Some(page.clone())),
        SourcePlace::Nexus(file) => nexus_file::page(file).map(Some),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenSource {
    url: Option<String>,
    /// Whether a person has to download it there.
    interactive: Option<bool>,
    /// How that was written before.
    page: Option<Link>,
    sha256: Digest,
}

impl TryFrom<WrittenSource> for Source {
    type Error = anyhow::Error;
    fn try_from(written: WrittenSource) -> Result<Self> {
        let interactive = written.interactive;
        let place = match (written.url, written.page) {
            (Some(url), None) if nexus_file::is_nexus(&url) => match interactive {
                None => SourcePlace::Nexus(url.as_str().try_into()?),
                Some(_) => bail!("leave out interactive: for Nexus it depends on the player"),
            },
            (Some(url), None) if interactive == Some(true) => match Link::try_from(url)? {
                page if page.as_str().starts_with("https://") => SourcePlace::Page(page),
                other => bail!("{other} isn't a web page, so it can't be interactive"),
            },
            (Some(url), None) => SourcePlace::Url(url.try_into()?),
            (None, Some(page)) if interactive.is_none() => SourcePlace::Page(page),
            (_, Some(_)) => bail!("write a page as url, with interactive = true"),
            (None, None) => bail!("a source needs a url"),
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
    /// It's only a `modset.toml` or `game.toml`.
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
    pub bytes: Archive,
}

#[derive(Clone, Debug)]
pub struct Package {
    pub origin: Origin,
    pub manifest: Manifest,
    /// The versions of others that it was made with.
    pub lock: Vec<Locked>,
}

/// What's at an address: a package, and its game if that comes with it.
#[derive(Clone, Debug)]
pub struct Fetched {
    pub package: Package,
    pub game: Option<Package>,
}

pub fn fetched(
    Definition {
        manifest,
        game,
        lock,
    }: Definition,
    origin: Origin,
) -> Fetched {
    let game = game.map(|manifest| Package {
        origin: origin.clone(),
        manifest,
        lock: lock.clone(),
    });
    Fetched {
        package: Package {
            origin,
            manifest,
            lock,
        },
        game,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_is_one_kind() {
        let kind = |text: &str| {
            let text = format!("{text}\nsha256 = '{}'", "0".repeat(64));
            let source = toml::from_str::<Source>(&text).ok()?;
            Some(match source.place {
                SourcePlace::Url(_) => "url",
                SourcePlace::Page(_) => "page",
                SourcePlace::Nexus(_) => "nexus",
            })
        };
        for (text, is) in [
            ("url = 'https://a.b/c.zip'", "url"),
            ("url = 'https://a.b/c.zip'\ninteractive = false", "url"),
            ("url = 'https://a.b/c'\ninteractive = true", "page"),
            ("page = 'https://a.b/c'", "page"),
            ("url = 'nxm://a/mods/1/files/2'", "nexus"),
        ] {
            assert_eq!(kind(text), Some(is), "{text}");
        }
        for bad in [
            "interactive = true",
            "url = 'file:///c'\ninteractive = true",
            "url = 'nxm://a/mods/1/files/2'\ninteractive = true",
            "url = 'https://a.b/c'\npage = 'https://a.b/c'",
        ] {
            assert_eq!(kind(bad), None, "{bad}");
        }
    }
}
