//! The game's Steam launch option: which one it should have, and seeing to it in the way that
//! the player chose.

use crate::agreed::Commands;
use crate::ask;
use crate::control::Control;
use crate::game::{Game, InSteam};
use crate::launch_debug;
use crate::launch_file;
use crate::package_id::PackageId;
use crate::platform::{self, AllChosen};
use crate::resolve::{self, Packages};
use crate::steam_client;
use anyhow::{Context, Result, bail};
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(Debug, PartialEq, Eq)]
pub enum Wanted {
    Nothing,
    /// What the packages need.
    Needed(String),
    /// What the applied set itself says, which goes over the player's own.
    Listed(String),
    /// Packages that each need a different one.
    Several(Vec<String>),
}

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Keep,
    Set(String),
    Clear,
    /// The player's own option is there.
    Conflict(String),
}

/// Those that packages say, except where another here settles it.
pub fn commands<'a>(packages: &AllChosen<'a>, all: &Packages) -> Commands<'a> {
    let said = packages
        .iter()
        .filter_map(|(id, p)| Some((*id, platform::command(p)?)))
        .collect();
    resolve::outermost(all, said)
}

/// `all` has the packages with nothing of their own too, and `env` is what goes in front.
pub fn wanted(
    set: &PackageId,
    packages: &AllChosen,
    all: &Packages,
    env: Option<String>,
) -> Wanted {
    let listed = packages.get(set);
    let listed = listed.is_some_and(|set| platform::command(set).is_some());
    let mut needed: BTreeSet<String> = commands(packages, all)
        .into_iter()
        .map(|(_, command)| command.clone())
        .collect();
    if needed.is_empty() && env.is_some() {
        needed.insert("%command%".to_owned());
    }
    let with_env = |option: String| match &env {
        Some(env) => format!("{env} {option}"),
        None => option,
    };
    let mut needed: Vec<String> = needed.into_iter().map(with_env).collect();
    match (needed.pop(), needed.is_empty()) {
        (None, _) => Wanted::Nothing,
        (Some(only), true) if listed => Wanted::Listed(only),
        (Some(only), true) => Wanted::Needed(only),
        (Some(last), false) => {
            needed.push(last);
            Wanted::Several(needed)
        }
    }
}

/// With layers, Steam only ever starts modset, which runs what the packages need itself. Gives both.
pub fn through_modset(wanted: Wanted, any_mods: bool) -> Result<(Wanted, Option<String>)> {
    let needed = match wanted {
        Wanted::Several(options) => bail!(
            "nothing changed: these mods need different launch commands, so put one that does it all in your set, under [platform.any], as launch.command = '…': {}",
            options.join("  and  ")
        ),
        Wanted::Listed(command) | Wanted::Needed(command) => Some(command),
        Wanted::Nothing if !any_mods => return Ok((Wanted::Nothing, None)),
        Wanted::Nothing => None,
    };
    let modset = own_path()?;
    let modset = modset.to_str().context("modset is in an odd folder")?;
    let is_plain = |c: char| c.is_alphanumeric() || "/._-+".contains(c);
    let modset = if modset.chars().all(is_plain) {
        modset.to_owned()
    } else {
        format!("\"{modset}\"")
    };
    Ok((Wanted::Needed(format!("{modset} launch %command%")), needed))
}

/// Steam may not look for programs where the player's terminal does, so it needs the whole path. The
/// one in `PATH` can be a link that stays the same when modset is updated.
fn own_path() -> Result<PathBuf> {
    let own = std::env::current_exe()?;
    let real = own.canonicalize()?;
    let path = std::env::var_os("PATH").unwrap_or_default();
    let mut found = std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("modset"));
    let linked = found.find(|file| file.canonicalize().is_ok_and(|file| file == real));
    Ok(linked.unwrap_or(own))
}

/// Sees to the launch option (or only says so, with `apply` off). `ours` is what modset last
/// set, or said to set; returns the same for afterwards.
pub fn update(
    game: &Game,
    wanted: &Wanted,
    ours: Option<&String>,
    control: Control,
    apply: bool,
) -> Option<String> {
    let reached = game
        .steam
        .as_ref()
        .and_then(|steam| Some((steam, read(steam, control)?)));
    let Some((steam, now)) = reached else {
        return by_hand(&game.name, wanted, ours);
    };
    let (step, option) = (decide(wanted, ours, &now), option(wanted));
    let step = match step {
        // Steam's file can be behind what the player has just put in.
        Step::Keep if *wanted == Wanted::Nothing && control != Control::Debug => {
            return by_hand(&game.name, wanted, ours);
        }
        Step::Keep => {
            if *wanted != Wanted::Nothing {
                say!("  the Steam launch option is right: {now}");
            }
            return ours.filter(|ours| **ours == now).cloned();
        }
        Step::Conflict(needs) => {
            say!("  your Steam launch option is in the way: {now}");
            say!("    these mods need: {needs}");
            if !(apply && replaces(wanted, control)) {
                say!(
                    "    to keep yours as well, put one that does both in your set, under [platform.any], as launch.command = '…'"
                );
                return None;
            }
            Step::Set(needs)
        }
        step @ (Step::Set(_) | Step::Clear) => step,
    };
    if control == Control::Paste {
        return by_hand(&game.name, wanted, ours);
    }
    let (from, to) = (shown(&now), shown(option));
    if !apply {
        say!("  Steam launch option: {from} -> {to}");
        return ours.cloned();
    }
    match write(steam, control, &now, option) {
        Ok(true) => {
            say!("  Steam launch option: {from} -> {to}");
            (step != Step::Clear).then(|| option.to_owned())
        }
        Ok(false) => by_hand(&game.name, wanted, ours),
        Err(e) => {
            say!("  couldn't set the Steam launch option: {e:#}");
            by_hand(&game.name, wanted, ours)
        }
    }
}

/// Whether the player agrees to have their own option replaced, if modset can do that.
fn replaces(wanted: &Wanted, control: Control) -> bool {
    match (wanted, control) {
        (Wanted::Needed(_), Control::Ask | Control::Restart | Control::Debug) => {
            ask::yes("  Replace yours with that?")
        }
        (Wanted::Needed(_), Control::Paste)
        | (Wanted::Nothing | Wanted::Listed(_) | Wanted::Several(_), _) => false,
    }
}

fn read(steam: &InSteam, control: Control) -> Option<String> {
    match control {
        Control::Debug => launch_debug::read(steam.app)
            .inspect_err(|e| say!("  couldn't ask Steam for the launch option: {e}"))
            .ok(),
        Control::Ask | Control::Restart | Control::Paste => {
            launch_file::read(&steam.root, steam.app).ok()
        }
    }
}

/// `false` if the player would rather not.
fn write(steam: &InSteam, control: Control, now: &str, option: &str) -> Result<bool> {
    let edit = || {
        if launch_file::read(&steam.root, steam.app)? != now {
            bail!("it was changed in the meantime, so apply again");
        }
        launch_file::write(&steam.root, steam.app, option)
    };
    match control {
        Control::Debug => launch_debug::write(steam.app, option).map(|()| true),
        Control::Restart => steam_client::while_closed(&steam.root, || true, edit),
        Control::Ask => {
            let agreed = || {
                say!("  Steam launch option to set: {}", shown(option));
                ask::yes("  Restart Steam now to do that? If not, you can set it yourself.")
            };
            steam_client::while_closed(&steam.root, agreed, edit)
        }
        Control::Paste => Ok(false),
    }
}

fn decide(wanted: &Wanted, ours: Option<&String>, now: &str) -> Step {
    let ours = ours.is_some_and(|ours| ours == now);
    match wanted {
        Wanted::Listed(option) if option == now => Step::Keep,
        // The player can put more around it.
        Wanted::Needed(option) if now.contains(option) => Step::Keep,
        Wanted::Listed(option) => Step::Set(option.clone()),
        Wanted::Needed(option) if ours || now.is_empty() => Step::Set(option.clone()),
        Wanted::Needed(option) => Step::Conflict(option.clone()),
        Wanted::Several(options) => Step::Conflict(options.join("  and  ")),
        Wanted::Nothing if ours => Step::Clear,
        Wanted::Nothing => Step::Keep,
    }
}

fn option(wanted: &Wanted) -> &str {
    match wanted {
        Wanted::Listed(option) | Wanted::Needed(option) => option,
        Wanted::Several(_) | Wanted::Nothing => "",
    }
}

/// Tells the player, and gives what they were told to set, so it can say to clear it later.
fn by_hand(game: &str, wanted: &Wanted, ours: Option<&String>) -> Option<String> {
    match (wanted, ours) {
        (Wanted::Listed(option) | Wanted::Needed(option), _) => {
            say!("  in Steam, open {game} > Properties, and set its launch options to:");
            say!("    {}", shown(option));
            Some(option.clone())
        }
        (Wanted::Several(options), _) => {
            say!(
                "  these mods need several Steam launch options, to combine yourself: {}",
                options.join("  and  ")
            );
            ours.cloned()
        }
        (Wanted::Nothing, Some(ours)) => {
            say!(
                "  in Steam, open {game} > Properties, and clear its launch options if they're still:"
            );
            say!("    {ours}");
            None
        }
        (Wanted::Nothing, None) => None,
    }
}

fn shown(option: &str) -> &str {
    if option.is_empty() { "(none)" } else { option }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choice::Choices;
    use crate::manifest::{Origin, Package};
    use crate::platform;

    #[test]
    fn never_replaces_the_players_own_option() {
        let mod_needs = Wanted::Needed("./mod %command%".to_owned());
        let (set, ours) = (
            Step::Set("./mod %command%".to_owned()),
            "./old %command%".to_owned(),
        );
        assert_eq!(decide(&mod_needs, None, ""), set);
        assert_eq!(decide(&mod_needs, None, "./mod %command%"), Step::Keep);
        assert_eq!(
            decide(&mod_needs, Some(&ours), "./old %command%"),
            set,
            "modset set the old one"
        );
        assert_eq!(
            decide(&mod_needs, Some(&ours), "mangohud %command%"),
            Step::Conflict("./mod %command%".to_owned())
        );
        assert_eq!(
            decide(&mod_needs, None, "mangohud ./mod %command%"),
            Step::Keep
        );
        let listed = Wanted::Listed("both %command%".to_owned());
        assert_eq!(
            decide(&listed, None, "mangohud %command%"),
            Step::Set("both %command%".to_owned())
        );
        assert_eq!(
            decide(&Wanted::Nothing, Some(&ours), "./old %command%"),
            Step::Clear
        );
        assert_eq!(
            decide(&Wanted::Nothing, Some(&ours), "mangohud %command%"),
            Step::Keep
        );
        assert_eq!(
            decide(&Wanted::Nothing, None, "mangohud %command%"),
            Step::Keep
        );
    }

    #[test]
    fn joins_what_packages_need() -> Result<()> {
        let wanted = |manifests: &[&str], env: Option<&str>| -> Result<Wanted> {
            let mut packages = crate::resolve::Packages::new();
            for (i, text) in manifests.iter().enumerate() {
                let manifest = toml::from_str(&format!("description = ''\nplatform.any.{text}"))?;
                let origin = Origin::Local("".into());
                packages.insert(
                    format!("git+https://t/r#p{i}").try_into()?,
                    Package {
                        origin,
                        manifest,
                        lock: Vec::new(),
                    },
                );
            }
            let chosen = platform::choose(&packages, &Choices::new(), None)?;
            Ok(super::wanted(
                &"git+https://t/r#p9".to_owned().try_into()?,
                &chosen,
                &packages,
                env.map(str::to_owned),
            ))
        };
        assert_eq!(
            wanted(&["files = {}"], Some("A=1"))?,
            Wanted::Needed("A=1 %command%".into())
        );
        assert_eq!(
            wanted(&["launch.command = './m %command%'"], Some("A=1"))?,
            Wanted::Needed("A=1 ./m %command%".into())
        );
        assert_eq!(
            wanted(&["launch.command = 'x'", "launch.command = 'y'"], None)?,
            Wanted::Several(vec!["x".into(), "y".into()])
        );
        let pack = "launch.command = 'z'\nrequires = { a = 'git+https://t/r#p0', b = 'git+https://t/r#p1' }";
        assert_eq!(
            wanted(
                &["launch.command = 'x'", "launch.command = 'y'", pack],
                None
            )?,
            Wanted::Needed("z".into()),
            "a set of them settles it"
        );
        assert_eq!(wanted(&["files = {}"], None)?, Wanted::Nothing);
        Ok(())
    }
}
