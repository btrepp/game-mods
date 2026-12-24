//! modset: make a game's folder match a set of mods.
//!
//!     modset add    SET MOD   # put a mod in a set
//!     modset plan   SET       # show what would change
//!     modset apply  SET       # change it
//!     modset update SET       # pick the newest releases
//!
//! A set is `~/.config/modset/sets/<name>.toml`, with a `.lock` beside it with exactly what was
//! picked. Packages come from wherever their names say. See docs/modset/ in the repo.

/// `println!` that ends quietly when stdout closes instead of panicking.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout(), $($t)*).is_err() {
            std::process::exit(0);
        }
    }};
}

mod app_data;
mod app_id;
mod archive;
mod args;
mod ask;
mod bps;
mod choice;
mod collect;
mod config;
mod control;
mod definition;
mod dest;
mod detect;
mod digest;
mod dirs;
mod download;
mod edit;
mod edit_set;
mod fetch;
mod folder;
mod format;
mod game;
mod game_dir;
mod git;
mod git_files;
mod git_folder;
mod git_object;
mod github;
mod hide;
mod ini;
mod json;
mod launch;
mod launch_debug;
mod launch_file;
mod link;
mod lock;
mod manage;
mod manifest;
mod manual;
mod package_id;
mod pick;
mod pkt_line;
mod plan;
mod platform;
mod program;
mod proton;
mod rel_path;
mod report;
mod resolve;
mod set_name;
mod settings;
mod state;
mod steam;
mod steam_client;
mod tag;
mod unpack;
mod vdf;
mod write;
mod written;
mod written_game;
mod written_game_place;

use anyhow::{Context, Result, bail};
use args::{Args, Asked, Command};
use choice::{Choices, GamePlace};
use game::Game;
use package_id::PackageId;
use resolve::Packages;
use std::collections::BTreeMap;

fn main() -> Result<()> {
    match args::parse(std::env::args().skip(1))? {
        Asked::Run(args) => run(args),
        Asked::Manage(asked) => manage::run(&asked),
        Asked::Help => {
            say!("{}", args::USAGE);
            Ok(())
        }
    }
}

fn run(args: Args) -> Result<()> {
    let steam = steam::installed(args.steam.as_deref())?;
    run_set(&args, &steam).with_context(|| args.set.to_string())
}

fn run_set(args: &Args, steam: &BTreeMap<app_id::AppId, Game>) -> Result<()> {
    let lock_file = config::lock_file(&args.config, &args.set);
    let lock = lock::load(&lock_file)?;
    let keep: &[lock::Locked] = match args.command {
        Command::Unapply => return unapply(args, lock.game, steam),
        Command::Update => &[],
        Command::Plan | Command::Apply => &lock.packages,
    };
    let picked = pick::set(&args.config, &args.set, &lock, keep)?;
    if args.command != Command::Plan && picked.lock != lock {
        lock::save(&lock_file, &picked.lock)?;
    }
    if args.command == Command::Update {
        report::updated(&args.set, &lock.packages, &picked.lock.packages);
        return Ok(());
    }
    let place = picked.lock.game.context(
        "which game is it for? None of its mods say, so put game = and its package in it",
    )?;
    let game = game::locate(&args.set, place, steam)?;
    update(args, &game, &picked.overrides, &picked.packages)
}

/// The same as applying a set with nothing in it.
fn unapply(
    args: &Args,
    place: Option<GamePlace>,
    steam: &BTreeMap<app_id::AppId, Game>,
) -> Result<()> {
    let place = place.context("it hasn't been applied")?;
    let game = game::locate(&args.set, place, steam)?;
    match state::load(&game)?.set {
        Some(set) if set == args.set => {}
        Some(other) => bail!("{} has {other} applied instead", game.name),
        None => bail!("{} has no set applied", game.name),
    }
    update(args, &game, &Choices::new(), &Packages::new())
}

/// Makes a game match a set, or for `plan`, says what that would change.
fn update(args: &Args, game: &Game, overrides: &Choices, packages: &Packages) -> Result<()> {
    report::game(game, packages, overrides);
    let exe_dir = resolve::game(packages).and_then(|(_, facts)| facts.exe_dir.as_ref());
    let platform = detect::platform(&game.dir, exe_dir);
    let chosen = platform::choose(packages, overrides, platform)?;
    let settings = settings::merge(packages, exe_dir)?;
    let state = state::load(game)?;
    if let Some(other) = state.set.as_ref().filter(|other| **other != args.set) {
        say!("  instead of {other}");
    }
    if game::is_updated(game, state.build) {
        say!(
            "  {} has updated since you last applied, so if a mod misbehaves, that may be why",
            game.name
        );
    }
    warn_missing(game, overrides, &chosen, exe_dir)?;
    let mut wanted = collect::files(&chosen, exe_dir, overrides)?;
    settings::overlay(&settings, &mut wanted)?;
    settings::mark(packages, exe_dir, &mut wanted)?;
    let hidden = hide::wanted(&chosen, exe_dir, overrides)?;
    hide::check(&hidden, &wanted)?;
    let hiding = hide::plan(
        hidden,
        &state.hidden,
        |dest| game_dir::is_there(game::root(game, dest.root)?, &dest.path),
        |dest| game_dir::is_aside(game::root(game, dest.root)?, &dest.path),
    )?;
    game::check_roots(game, wanted.keys())?;
    let installs: Vec<dest::Dest> = wanted.keys().cloned().collect();
    let mut plan = plan::make(wanted, &settings, &state, |dest| {
        hide::read(game, &hiding, dest)
    })?;
    plan.hiding = hiding;
    report::plan(&plan);
    let theirs = collect::external(&chosen, exe_dir, overrides)?;
    let env = proton::overrides(installs.iter().chain(&theirs), exe_dir, platform);
    let launch = launch::wanted(&PackageId::Set(args.set.clone()), &chosen, packages, env);
    let apply = args.command != Command::Plan;
    let mut after = if apply {
        let set = (!resolve::no_mods(packages)).then(|| args.set.clone());
        write::apply(game, &plan, &state, set)?
    } else {
        state
    };
    let ours = launch::update(
        game,
        &launch,
        after.launch.as_ref(),
        config::control(&args.config)?,
        apply,
    );
    if apply {
        after.launch = ours;
        after.build = game::build(game).filter(|_| !resolve::no_mods(packages));
        state::save(game, &after)?;
        say!("  done");
    }
    Ok(())
}

/// Only a warning: another version of the same mod may have other files.
fn warn_missing(
    game: &Game,
    choices: &Choices,
    packages: &platform::AllChosen,
    exe_dir: Option<&rel_path::RelPath>,
) -> Result<()> {
    let exists = |dest: &dest::Dest| {
        game::root(game, dest.root).is_ok_and(|root| game_dir::exists(root, &dest.path))
    };
    for (id, chosen) in packages {
        if choices.get(id).is_some_and(|choice| choice.external) {
            for dest in collect::missing(chosen, exe_dir, exists)? {
                say!("  warning: your set says {id} is already installed, but {dest} isn't there");
            }
        }
    }
    Ok(())
}
