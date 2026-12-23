//! The game's Steam launch option. Steam owns it, so it's read and set by asking the running
//! Steam, through its debug interface; without that, the player is told what to do.

use crate::app_id::AppId;
use crate::game::Game;
use crate::resolve::Packages;
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use steam_input::endpoint::Endpoint;
use steam_input::steam;

#[derive(Debug, PartialEq, Eq)]
pub enum Wanted {
    Nothing,
    /// What the packages need.
    Needed(String),
    /// What the player's list says, which goes over anything.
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

pub fn wanted(listed: Option<&String>, packages: &Packages) -> Wanted {
    if let Some(listed) = listed {
        return Wanted::Listed(listed.clone());
    }
    let needed: BTreeSet<&String> = packages
        .values()
        .filter_map(|p| p.manifest.install.launch.as_ref())
        .collect();
    match (needed.first(), needed.last()) {
        (Some(one), Some(last)) if one == last => Wanted::Needed((*one).clone()),
        (Some(_), Some(_)) => Wanted::Several(needed.into_iter().cloned().collect()),
        (None, _) | (_, None) => Wanted::Nothing,
    }
}

/// Sees to the launch option (or only says so, with `apply` off). `ours` is what modset last
/// set; returns the same for afterwards.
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
        by_hand(wanted, ours);
        return ours.cloned();
    };
    let (step, option) = (decide(wanted, ours, &now), option(wanted));
    match step {
        Step::Keep => return ours.filter(|ours| **ours == now).cloned(),
        Step::Conflict(needs) => {
            say!("  your Steam launch option is in the way: {now}");
            say!("    these mods need: {needs}");
            say!("    put one that does both in your list, as [game] launch = \"…\"");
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
            by_hand(wanted, ours);
            ours.cloned()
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

fn by_hand(wanted: &Wanted, ours: Option<&String>) {
    match (wanted, ours) {
        (Wanted::Listed(option) | Wanted::Needed(option), _) => {
            say!("  set this Steam launch option yourself: {}", shown(option));
        }
        (Wanted::Several(options), _) => {
            say!(
                "  these mods need several Steam launch options, to combine yourself: {}",
                options.join("  and  ")
            );
        }
        (Wanted::Nothing, Some(ours)) => say!("  clear this Steam launch option yourself: {ours}"),
        (Wanted::Nothing, None) => {}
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
}
