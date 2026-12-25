//! What a package says that others can give it: a tool its values and files, and a loader its folder. The catalogue shows it, and modset holds mods to it, so that it can't
//! fall behind what the tool does.

use anyhow::{Result, bail};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Stands for every name, for a tool like one that sets whatever is in a file.
const ANY: &str = "*";

#[derive(Clone, Debug, Default)]
pub struct Takes {
    /// Values, by name.
    pub args: BTreeMap<String, Input>,
    /// Files, by name.
    pub with: BTreeMap<String, Input>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    description: String,
    example: serde_json::Value,
}

/// Stops at a name that the tool doesn't have.
pub fn check<'a>(
    tool: &str,
    takes: &Takes,
    args: impl IntoIterator<Item = &'a String>,
    with: impl IntoIterator<Item = &'a String>,
) -> Result<()> {
    let has = |known: &BTreeMap<String, Input>, name: &str| {
        known.contains_key(name) || known.contains_key(ANY)
    };
    let arg = args.into_iter().find(|name| !has(&takes.args, name));
    let file = with.into_iter().find(|name| !has(&takes.with, name));
    let unknown = match (arg, file) {
        (Some(name), _) => format!("args.{name}"),
        (None, Some(name)) => format!("with.{name}"),
        (None, None) => return Ok(()),
    };
    match list(takes).as_str() {
        "" => bail!("{tool} has no {unknown}. It takes nothing"),
        list => bail!("{tool} has no {unknown}. It takes:{list}"),
    }
}

pub fn in_words(input: &Input) -> String {
    format!("{}, like {}", input.description, input.example)
}

fn list(takes: &Takes) -> String {
    let lines = |kind: &'static str, inputs: &BTreeMap<String, Input>| -> Vec<String> {
        let line =
            |(name, input): (&String, &Input)| format!("\n  {kind}.{name}: {}", in_words(input));
        inputs.iter().map(line).collect()
    };
    [lines("args", &takes.args), lines("with", &takes.with)]
        .concat()
        .concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(names: &[&str]) -> BTreeMap<String, Input> {
        let input = Input {
            description: "what to drop".to_owned(),
            example: serde_json::json!(["a"]),
        };
        let named = |name: &&str| ((*name).to_owned(), input.clone());
        names.iter().map(named).collect()
    }

    fn error(takes: &Takes, args: &[&str], with: &[&str]) -> Option<String> {
        let owned = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };
        let checked = check("t", takes, &owned(args), &owned(with));
        checked.err().map(|error| error.to_string())
    }

    #[test]
    fn stops_at_names_it_does_not_have() {
        let takes = Takes {
            args: inputs(&["drop"]),
            with: BTreeMap::new(),
        };
        assert_eq!(error(&takes, &["drop"], &[]), None);
        let is = "t has no args.dorp. It takes:\n  args.drop: what to drop, like [\"a\"]";
        assert_eq!(error(&takes, &["drop", "dorp"], &[]).as_deref(), Some(is));
        assert!(error(&takes, &[], &["drop"]).is_some());
    }

    #[test]
    fn any_name_or_nothing() {
        let takes = Takes {
            args: inputs(&[ANY]),
            with: BTreeMap::new(),
        };
        assert_eq!(error(&takes, &["whatever"], &[]), None);
        assert!(error(&takes, &[], &["patch"]).is_some());
        assert_eq!(error(&Takes::default(), &[], &[]), None);
        let is = "t has no args.a. It takes nothing";
        assert_eq!(error(&Takes::default(), &["a"], &[]).as_deref(), Some(is));
    }
}
