//! How git's messages are cut into lines: each starts with its length, as four hex digits.

use anyhow::{Context, Result, bail};

/// Ends a message.
pub const FLUSH: &str = "0000";
/// Comes between a command and its arguments.
pub const DELIMITER: &str = "0001";

pub fn line(text: &str) -> String {
    format!("{:04x}{text}\n", text.len().saturating_add(5))
}

/// The lines' contents, without the flushes and delimiters.
pub fn lines(mut message: &[u8]) -> Result<Vec<&[u8]>> {
    let mut lines = Vec::new();
    while !message.is_empty() {
        let (length, rest) = message.split_at_checked(4).context("it's cut short")?;
        let length = usize::from_str_radix(std::str::from_utf8(length)?, 16)?;
        if length < 4 {
            message = rest;
            continue;
        }
        let Some((line, rest)) = length.checked_sub(4).and_then(|n| rest.split_at_checked(n))
        else {
            bail!("it's cut short");
        };
        lines.push(line);
        message = rest;
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes() -> Result<()> {
        let message = format!("{}{DELIMITER}{}{FLUSH}", line("ls-refs"), line("x"));
        assert_eq!(message, "000cls-refs\n00010006x\n0000");
        assert_eq!(lines(message.as_bytes())?, [&b"ls-refs\n"[..], b"x\n"]);
        assert!(lines(b"0009abc").is_err());
        assert!(lines(b"<!DOCTYPE").is_err());
        Ok(())
    }
}
