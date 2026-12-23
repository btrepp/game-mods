//! steam-input — drive Steam Input live through the Steam client's own JS API.
//!
//! Steam's UI is a CEF app; with remote debugging enabled (create
//! `~/.local/share/Steam/.cef-enable-remote-debugging`, restart Steam once) its
//! `SharedJSContext` accepts DevTools commands on localhost:8080. From another
//! machine: `ssh -L 8080:localhost:8080 deck@<host>`.
//!
//!     steam-input targets                            # is debugging on?
//!     steam-input api                                # SteamClient.Input functions
//!     steam-input current APPID [--controller N]     # the layout in use
//!     steam-input select APPID URL [--controller N]  # switch layout, no restart
//!     steam-input path APPID [--controller N]        # file behind the current layout
//!     steam-input reload APPID [--controller N]      # re-read that file, live
//!     steam-input eval 'JS'                          # anything else
//!
//! All take `--cdp host:port` (default 127.0.0.1:8080).

/// `println!` that ends quietly when stdout closes instead of panicking.
macro_rules! say {
    ($($t:tt)*) => {{
        use std::io::Write as _;
        if writeln!(std::io::stdout(), $($t)*).is_err() {
            std::process::exit(0);
        }
    }};
}

mod app_id;
mod args;
mod cmd;
mod config_url;
mod controller;
mod js;
mod layout;
mod lookup;
mod options;
mod print;

use anyhow::{Result, bail};
use cmd::{api, current, eval, path, reload, select, targets};
use steam_input::{cdp, endpoint, steam};

const USAGE: &str =
    "usage: steam-input <targets|api|current|select|path|reload|eval> … [--cdp host:port]";

fn main() -> Result<()> {
    let mut argv = std::env::args().skip(1);
    let sub = argv.next().unwrap_or_default();
    let a = args::parse(argv)?;
    match sub.as_str() {
        "targets" => targets::run(&a),
        "api" => api::run(&a),
        "current" => current::run(&a),
        "select" => select::run(&a),
        "path" => path::run(&a),
        "reload" => reload::run(&a),
        "eval" => eval::run(&a),
        other => bail!("unknown command {other:?}\n{USAGE}"),
    }
}
