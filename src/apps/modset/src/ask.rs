//! Questions for the player.

use std::io::{IsTerminal, Write};

/// Whether there's a player to answer.
pub fn can() -> bool {
    std::io::stdin().is_terminal() && std::io::stdout().is_terminal()
}

/// No, unless they say so. A script is never asked.
pub fn yes(question: &str) -> bool {
    let (input, mut output) = (std::io::stdin(), std::io::stdout());
    if !can() {
        return false;
    }
    let mut answer = String::new();
    let asked = write!(output, "{question} [y/N] ").and_then(|()| output.flush());
    asked.is_ok()
        && input.read_line(&mut answer).is_ok()
        && ["y", "yes"].contains(&answer.trim().to_lowercase().as_str())
}
