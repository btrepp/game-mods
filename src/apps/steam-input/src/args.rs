//! The command line as plain data: positionals plus `--flag value` pairs.

use anyhow::{Result, anyhow};

pub struct Args {
    pub positional: Vec<String>,
    pub flags: Vec<(String, String)>,
}

/// Every `--x` takes a value; everything else is positional.
pub fn parse(it: impl IntoIterator<Item = String>) -> Result<Args> {
    let mut it = it.into_iter();
    let mut args = Args {
        positional: vec![],
        flags: vec![],
    };
    while let Some(a) = it.next() {
        if a.starts_with("--") {
            let v = it.next().ok_or_else(|| anyhow!("{a} needs a value"))?;
            args.flags.push((a, v));
        } else {
            args.positional.push(a);
        }
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn splits_flags_and_positionals() -> Result<()> {
        let a = parse(strs(&["3357650", "--controller", "1", "url"]))?;
        assert_eq!(a.positional, strs(&["3357650", "url"]));
        assert_eq!(a.flags, vec![("--controller".to_string(), "1".to_string())]);
        Ok(())
    }

    #[test]
    fn flag_without_value_is_an_error() {
        assert!(parse(strs(&["--cdp"])).is_err());
    }
}
