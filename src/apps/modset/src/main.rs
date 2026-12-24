//! modset: make a game's folder match a set of mods.
//!
//!     modset add    SET MOD   # put a mod in a set
//!     modset plan   SET       # show what would change
//!     modset apply  SET       # change it
//!     modset update SET       # pick the newest releases
//!     modset launch COMMAND   # what Steam starts instead of the game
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
mod copies;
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
mod layers;
mod link;
mod lock;
mod manage;
mod manifest;
mod manual;
mod moving;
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
mod start;
mod state;
mod steam;
mod steam_client;
mod tag;
mod tree;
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
use moving::Leaving;
use package_id::PackageId;
use resolve::Packages;
use std::collections::BTreeMap;

fn main() -> Result<()> {
    match args::parse(std::env::args().skip(1))? {
        Asked::Run(args) => run(args),
        Asked::Manage(asked) => manage::run(&asked),
        Asked::Launch(game) => start::run(&game),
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
    let preferences = config::preferences(&args.config)?;
    let (state, any_mods) = (state::load(game)?, !resolve::no_mods(packages));
    let apply = args.command != Command::Plan;
    if let Some(other) = state.set.as_ref().filter(|other| **other != args.set) {
        say!("  instead of {other}");
    }
    if game::is_updated(game, state.build) {
        say!(
            "  {} has updated since you last applied, so if a mod misbehaves, that may be why",
            game.name
        );
    }
    let before = in_layer(game, state.overlay)?;
    let overlay = if any_mods {
        layers::suit(preferences.files, game)
    } else {
        state.overlay
    };
    let game = &in_layer(game, overlay)?;
    warn_missing(game, overrides, &chosen, exe_dir)?;
    let mut wanted = collect::files(&chosen, exe_dir, overrides)?;
    settings::overlay(&settings, &mut wanted)?;
    settings::mark(packages, exe_dir, &mut wanted)?;
    let hidden = hide::wanted(&chosen, exe_dir, overrides)?;
    hide::check(&hidden, &wanted)?;
    game::check_roots(game, wanted.keys())?;
    let theirs = collect::external(&chosen, exe_dir, overrides)?;
    let env = proton::overrides(wanted.keys().chain(&theirs), exe_dir, platform);
    let launch = launch::wanted(&PackageId::Set(args.set.clone()), &chosen, packages, env);
    let (launch, command) = if overlay {
        launch::through_modset(launch, any_mods)?
    } else {
        (launch, None)
    };
    if overlay && apply && any_mods {
        if game::is_running(game) {
            bail!("nothing changed: quit the game first"); // or trying the layers would fail
        }
        layers::command(game).context(
            "to copy them into its folder instead, put files = \"copy\" in modset's config.toml",
        )?;
    }
    let moves = state.overlay != overlay && state::is_installed(&state);
    let leaving = moves.then(|| take_out(&before, &state)).transpose()?;
    let still = match leaving {
        Some(_) => &state::State::default(),
        None => &state,
    };
    let plan = plan(game, wanted, &settings, hidden, still, leaving.as_ref())?;
    if let Some(leaving) = &leaving {
        report::moving(overlay);
        report::plan(leaving.from, &leaving.plan);
    }
    report::plan(game, &plan);
    let mut after = if apply {
        write::check(game, &plan)?;
        let state = match &leaving {
            Some(leaving) => write::apply(leaving.from, &leaving.plan, &state, state.set.clone())?,
            None => state,
        };
        let set = any_mods.then(|| args.set.clone());
        write::apply(game, &plan, &state, set)?
    } else {
        state
    };
    let control = preferences.launch_options;
    let ours = launch::update(game, &launch, after.launch.as_ref(), control, apply);
    if apply {
        after.launch = ours;
        after.command = command;
        after.overlay = overlay && any_mods;
        after.build = game::build(game).filter(|_| any_mods);
        state::save(game, &after)?;
        if overlay && !any_mods {
            report::leftovers(layers::leftovers(game).as_deref());
        }
        say!("  done");
    }
    Ok(())
}

/// The game with its mods in modset's folder over it, or in its own.
fn in_layer(game: &Game, overlay: bool) -> Result<Game> {
    let layer = overlay.then(|| layers::folder(game)).transpose()?;
    Ok(Game {
        layer,
        ..game.clone()
    })
}

fn plan(
    game: &Game,
    wanted: collect::WantedFiles,
    settings: &settings::Fixed,
    hidden: hide::Hidden,
    state: &state::State,
    leaving: Option<&Leaving>,
) -> Result<plan::Plan> {
    let root = |dest: &dest::Dest| game::root(game, dest.root);
    let hiding = hide::plan(
        hidden,
        &state.hidden,
        |dest| match leaving {
            Some(leaving) => moving::is_there(leaving, game, dest),
            None => game_dir::is_there(&root(dest)?, &dest.path),
        },
        |dest| game_dir::is_aside(&root(dest)?, &dest.path),
    )?;
    let stale = copies::stale(game, &state.copies, settings)?;
    let mut state = state.clone();
    state.settings.retain(|made| !stale.contains(&made.file));
    let mut plan = plan::make(wanted, settings, &state, |dest| match leaving {
        Some(leaving) => moving::read(leaving, game, dest),
        None if stale.contains(dest) => game_dir::read_below(&root(dest)?, &dest.path),
        None => hide::read(game, &hiding, dest),
    })?;
    plan.copies = copies::after(game, &state.copies, &stale, &plan.edit)?;
    plan.stale = stale;
    plan.hiding = hiding;
    Ok(plan)
}

/// Taking all of modset's out of where it was put before.
fn take_out<'a>(game: &'a Game, state: &state::State) -> Result<Leaving<'a>> {
    let nothing = (collect::WantedFiles::new(), settings::Fixed::new());
    let hidden = hide::Hidden::new();
    let plan = plan(game, nothing.0, &nothing.1, hidden, state, None)?;
    Ok(Leaving { from: game, plan })
}

/// Only a warning: another version of the same mod may have other files.
fn warn_missing(
    game: &Game,
    choices: &Choices,
    packages: &platform::AllChosen,
    exe_dir: Option<&rel_path::RelPath>,
) -> Result<()> {
    let exists = |dest: &dest::Dest| {
        game::root(game, dest.root).is_ok_and(|root| game_dir::exists(&root, &dest.path))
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
