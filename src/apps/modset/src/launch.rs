//! The game's Steam launch option. Steam owns it, so it's read and set by asking the running
//! Steam, through its debug interface; without that, the player is told what to do.

use crate::app_id::AppId;
use crate::dll_name::DllName;
use crate::game::Game;
use crate::package_id::PackageId;
use crate::platform::AllChosen;
use crate::resolve::{self, Packages};
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use steam_input::endpoint::Endpoint;
use steam_input::steam;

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

/// `all` has the packages with nothing of their own too.
pub fn wanted(set: &PackageId, packages: &AllChosen, all: &Packages) -> Wanted {
    let listed = packages.get(set);
    let listed = listed.is_some_and(|set| set.variant.launch.command.is_some());
    let said = packages
        .iter()
        .filter_map(|(id, p)| Some((*id, p.variant.launch.command.clone()?)))
        .collect();
    let mut needed: BTreeSet<String> = resolve::outermost(all, said)
        .into_iter()
        .map(|(_, command)| command)
        .collect();
    let env = overrides(packages);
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

/// Tells Proton to use the mods' DLLs. Windows always looks in the game folder first.
fn overrides(packages: &AllChosen) -> Option<String> {
    let dlls: BTreeSet<&DllName> = packages
        .values()
        .flat_map(|p| &p.variant.launch.dll_overrides)
        .collect();
    let names: Vec<String> = dlls.into_iter().map(ToString::to_string).collect();
    (cfg!(target_os = "linux") && !names.is_empty())
        .then(|| format!("WINEDLLOVERRIDES=\"{}=n,b\"", names.join(",")))
}

/// Sees to the launch option (or only says so, with `apply` off). `ours` is what modset last
/// set, or said to set; returns the same for afterwards.
pub fn update(
    game: &Game,
    wanted: &Wanted,
    ours: Option<&String>,
    steam: Option<&Endpoint>,
    apply: bool,
) -> Option<String> {
    let reached = steam
        .zip(game.steam.as_ref())
        .and_then(|(at, game)| Some((at, game.app, get(at, game.app).ok()?)));
    let Some((at, app, now)) = reached else {
        return by_hand(wanted, ours);
    };
    let (step, option) = (decide(wanted, ours, &now), option(wanted));
    match step {
        Step::Keep => return ours.filter(|ours| **ours == now).cloned(),
        Step::Conflict(needs) => {
            say!("  your Steam launch option is in the way: {now}");
            say!("    these mods need: {needs}");
            say!(
                "    put one that does both in your set, under [platform.any], as launch.command = '…'"
            );
            return None;
        }
        Step::Set(_) | Step::Clear if !apply => {
            say!(
                "  Steam launch option: {} -> {}",
                shown(&now),
                shown(option)
            );
            return ours.cloned();
        }
        Step::Set(_) | Step::Clear => {}
    }
    match set(at, app, option) {
        Ok(()) => {
            say!(
                "  Steam launch option: {} -> {}",
                shown(&now),
                shown(option)
            );
            (step != Step::Clear).then(|| option.to_owned())
        }
        Err(e) => {
            say!("  couldn't set the Steam launch option: {e:#}");
            by_hand(wanted, ours)
        }
    }
}

fn decide(wanted: &Wanted, ours: Option<&String>, now: &str) -> Step {
    let ours = ours.is_some_and(|ours| ours == now);
    match wanted {
        Wanted::Listed(option) | Wanted::Needed(option) if option == now => Step::Keep,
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
fn by_hand(wanted: &Wanted, ours: Option<&String>) -> Option<String> {
    match (wanted, ours) {
        (Wanted::Listed(option) | Wanted::Needed(option), _) => {
            say!("  set this Steam launch option yourself: {}", shown(option));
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
            say!("  clear this Steam launch option yourself, if it's still set: {ours}");
            None
        }
        (Wanted::Nothing, None) => None,
    }
}

fn shown(option: &str) -> &str {
    if option.is_empty() { "(none)" } else { option }
}

/// Reads the option once Steam has the app's details.
fn get(at: &Endpoint, app: AppId) -> Result<String> {
    let value = steam::run(at, &details_js(app, "true"))?;
    Ok(value
        .as_str()
        .context("Steam gave no launch option")?
        .to_owned())
}

/// Sets the option and waits until Steam says it has it.
fn set(at: &Endpoint, app: AppId, option: &str) -> Result<()> {
    let text = serde_json::to_string(option)?; // a JSON string is a JS one
    let wait = details_js(app, &format!("now === {text}"));
    steam::run(
        at,
        &format!(
            "(SteamClient.Apps.SetAppLaunchOptions({}, {text}), {wait})",
            app.0
        ),
    )?;
    Ok(())
}

/// A promise of the launch option, `now`, as soon as `done` holds.
fn details_js(app: AppId, done: &str) -> String {
    format!(
        "new Promise((ok, no) => {{
            const late = setTimeout(() => {{ stop(); no(new Error('no answer from Steam')) }}, 5000);
            const watch = SteamClient.Apps.RegisterForAppDetails({}, d => {{
                const now = d?.strLaunchOptions;
                if (typeof now === 'string' && ({done})) {{ clearTimeout(late); setTimeout(stop, 0); ok(now) }}
            }});
            const stop = () => watch.unregister();
        }})",
        app.0
    )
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

    #[cfg(target_os = "linux")] // they're for Proton
    #[test]
    fn joins_dll_overrides() -> Result<()> {
        let wanted = |manifests: &[&str]| -> Result<Wanted> {
            let mut packages = crate::resolve::Packages::new();
            for (i, text) in manifests.iter().enumerate() {
                let manifest = toml::from_str(&format!("description = ''\nplatform.any.{text}"))?;
                let origin = Origin::Local("".into());
                packages.insert(
                    format!("github:t/p{i}").try_into()?,
                    Package { origin, manifest },
                );
            }
            let chosen = platform::choose(&packages, &Choices::new(), None)?;
            Ok(super::wanted(
                &"github:t/p9".to_owned().try_into()?,
                &chosen,
                &packages,
            ))
        };
        let (a, b) = (
            "launch.dll-overrides = ['dwmapi']",
            "launch.dll-overrides = ['xinput1_3', 'dwmapi']",
        );
        let both = r#"WINEDLLOVERRIDES="dwmapi,xinput1_3=n,b""#;
        assert_eq!(
            wanted(&[a, b])?,
            Wanted::Needed(format!("{both} %command%"))
        );
        assert_eq!(
            wanted(&[a, b, "launch.command = './m %command%'"])?,
            Wanted::Needed(format!("{both} ./m %command%"))
        );
        assert_eq!(
            wanted(&["launch.command = 'x'", "launch.command = 'y'"])?,
            Wanted::Several(vec!["x".into(), "y".into()])
        );
        let pack = "launch.command = 'z'\nrequires = { a = 'github:t/p0', b = 'github:t/p1' }";
        assert_eq!(
            wanted(&["launch.command = 'x'", "launch.command = 'y'", pack])?,
            Wanted::Needed("z".into()),
            "a set of them settles it"
        );
        assert_eq!(wanted(&["files = {}"])?, Wanted::Nothing);
        Ok(())
    }
}
