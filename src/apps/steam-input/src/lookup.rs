//! Reading values back out of `Args`.

use crate::args::Args;
use anyhow::{Context, Result, anyhow};
use std::str::FromStr;

/// The last value given for a flag.
pub fn flag<'a>(a: &'a Args, name: &str) -> Option<&'a str> {
    a.flags
        .iter()
        .rev()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

/// The n-th positional argument, named for the error message.
pub fn positional<'a>(a: &'a Args, n: usize, what: &str) -> Result<&'a str> {
    a.positional
        .get(n)
        .map(String::as_str)
        .ok_or_else(|| anyhow!("missing {what}"))
}

/// Parse a flag's value into `T`, or use `default` when it's absent.
pub fn parsed_or<T: FromStr>(a: &Args, name: &str, default: T) -> Result<T>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    flag(a, name).map_or(Ok(default), |v| {
        v.parse().with_context(|| format!("{name} {v}"))
    })
}
