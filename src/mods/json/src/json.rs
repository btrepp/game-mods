//! Changes values in JSON text and leaves everything else as it was, down to the spaces.

use anyhow::{Context, Result, bail};
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::value::RawValue;
use std::fmt;
use std::ops::Range;

/// The text with the value at `path` set, and its old one: `None` if it wasn't there.
pub fn set(text: &str, path: &[String], value: &str) -> Result<(String, Option<String>)> {
    let text = if text.trim().is_empty() { "{}" } else { text };
    match find(text, path)? {
        Found::Value { object, index } => {
            let at = object.member(index)?;
            let old = part(text, at)?;
            if is_group(old) || is_group(value) {
                bail!("{} is more than one value", path.join("."));
            }
            Ok((replace(text, at, value)?, Some(old.to_owned())))
        }
        Found::Missing { object, rest } => Ok((insert(text, &object, rest, value)?, None)),
    }
}

/// The text without the value at `path`, if it's still `value`; or with its value from before.
pub fn restore(
    text: &str,
    path: &[String],
    value: &str,
    was: Option<&str>,
) -> Result<Option<String>> {
    let Found::Value { object, index } = find(text, path)? else {
        return Ok(None);
    };
    let at = object.member(index)?;
    if part(text, at)? != value {
        return Ok(None);
    }
    match was {
        Some(was) => replace(text, at, was),
        None => remove(text, path),
    }
    .map(Some)
}

/// Takes the group it was in along if that has nothing else, as it was most likely made for this.
fn remove(text: &str, path: &[String]) -> Result<String> {
    let Found::Value { object, index } = find(text, path)? else {
        bail!("{} isn't there", path.join("."));
    };
    match path.split_last() {
        Some((_, group)) if object.members.len() == 1 && !group.is_empty() => remove(text, group),
        Some(_) | None => replace(text, &around(text, &object, index)?, ""),
    }
}

fn is_group(value: &str) -> bool {
    value.starts_with(['{', '['])
}

/// Where something is in the text.
type Span = Range<usize>;

struct Object {
    /// Just after its `{`.
    inside: usize,
    /// Each name, and where its value is.
    members: Vec<(String, Span)>,
}

impl Object {
    fn member(&self, index: usize) -> Result<&Span> {
        let member = self.members.get(index);
        member.map(|(_, at)| at).context("no such member")
    }
}

enum Found<'a> {
    Value {
        object: Object,
        index: usize,
    },
    /// `object` has nothing called the first of `rest`.
    Missing {
        object: Object,
        rest: &'a [String],
    },
}

fn find<'a>(text: &str, path: &'a [String]) -> Result<Found<'a>> {
    // Some editors put a mark in front, which isn't JSON.
    let body = text.trim_start_matches('\u{feff}');
    let mut at = text.len().saturating_sub(body.len())..text.len();
    let mut rest = path;
    loop {
        let object = object(text, &at)?;
        let (name, deeper) = rest.split_first().context("a value needs a name")?;
        let Some(index) = object.members.iter().position(|(n, _)| n == name) else {
            return Ok(Found::Missing { object, rest });
        };
        if deeper.is_empty() {
            return Ok(Found::Value { object, index });
        }
        at = object.member(index)?.clone();
        rest = deeper;
    }
}

fn object(text: &str, at: &Span) -> Result<Object> {
    let own = part(text, at)?;
    let Members(members) =
        serde_json::from_str(own).context("it isn't JSON with names and values there")?;
    let start = own.find('{').context("it has no {")?;
    let place = |(name, value): (String, &RawValue)| {
        let value = value.get();
        // It's borrowed from the text, so this is where.
        let start = value.as_ptr().addr().checked_sub(text.as_ptr().addr())?;
        Some((name, start..start.checked_add(value.len())?))
    };
    Ok(Object {
        inside: at.start.saturating_add(start).saturating_add(1),
        members: members
            .into_iter()
            .map(place)
            .collect::<Option<_>>()
            .context("it's too long")?,
    })
}

/// Before the last `}`, laid out like the first member.
fn insert(text: &str, object: &Object, path: &[String], value: &str) -> Result<String> {
    let mut path = path.iter().rev();
    let name = |name: &String| serde_json::to_string(name);
    let last = name(path.next().context("a value needs a name")?)?;
    let member = path.try_fold(format!("{last}: {value}"), |inner, outer| {
        anyhow::Ok(format!("{}: {{{inner}}}", name(outer)?))
    })?;
    let (at, member) = match object.members.last() {
        Some((_, last)) => {
            let inside = part(text, &(object.inside..text.len()))?;
            let gap = inside.split('"').next().unwrap_or_default();
            (last.end, format!(",{gap}{member}"))
        }
        None => (object.inside, member),
    };
    replace(text, &(at..at), &member)
}

/// A member with its name, and the comma that goes with it.
fn around(text: &str, object: &Object, index: usize) -> Result<Span> {
    let end = object.member(index)?.end;
    if let Some(before) = index.checked_sub(1) {
        return Ok(object.member(before)?.end..end);
    }
    if object.members.len() == 1 {
        return Ok(object.inside..end);
    }
    let comma = part(text, &(end..text.len()))?.find(',');
    let comma = comma.context("it has no comma")?;
    Ok(object.inside..end.saturating_add(comma).saturating_add(1))
}

fn part<'a>(text: &'a str, at: &Span) -> Result<&'a str> {
    text.get(at.clone()).context("it's cut short")
}

fn replace(text: &str, at: &Span, with: &str) -> Result<String> {
    let before = part(text, &(0..at.start))?;
    let after = part(text, &(at.end..text.len()))?;
    Ok(format!("{before}{with}{after}"))
}

/// In the order they're written.
struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Members<'a> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> std::result::Result<Self, D::Error> {
        struct Each;
        impl<'de> Visitor<'de> for Each {
            type Value = Vec<(String, &'de RawValue)>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("names and values")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                let mut all = Vec::new();
                while let Some(member) = map.next_entry()? {
                    all.push(member);
                }
                Ok(all)
            }
        }
        from.deserialize_map(Each).map(Self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "{\n\t\"v\": \"1.16\",\n\t\"mods\":\n\t{\n\t\t\"A\": { \"on\": false, \"paks\": [\"a,b\"] },\n\t\t\"B\": {\"x\": 0}\n\t}\n}\n";

    fn path(text: &str) -> Vec<String> {
        text.split('.').map(str::to_owned).collect()
    }

    #[test]
    fn changes_only_that_value_and_puts_it_back() -> Result<()> {
        for (at, value, old, line) in [
            ("mods.A.on", "true", Some("false"), "\"A\": { \"on\": true,"),
            (
                "mods.B.on",
                "true",
                None,
                "\"B\": {\"x\": 0,\"on\": true}\n",
            ),
            (
                "mods.C.on",
                "true",
                None,
                "},\n\t\t\"C\": {\"on\": true}\n\t}",
            ),
            ("w", "1", None, "\t},\n\t\"w\": 1\n}"),
            ("v", "\"2\"", Some("\"1.16\""), "\"v\": \"2\","),
        ] {
            let (after, was) = set(FILE, &path(at), value)?;
            assert_eq!(was.as_deref(), old, "{at}");
            assert!(after.contains(line), "{at}: {after}");
            assert_eq!(set(&after, &path(at), value)?.0, after);
            assert_eq!(restore(&after, &path(at), "5", old)?, None, "changed since");
            let back = restore(&after, &path(at), value, old)?.context("not restored")?;
            assert_eq!(back, FILE, "{at}");
        }
        Ok(())
    }

    #[test]
    fn takes_out_the_first_and_only() -> Result<()> {
        let gone = |text, at| restore(text, &path(at), "1", None);
        assert_eq!(
            gone("{ \"a\": 1, \"b\": 2}", "a")?.as_deref(),
            Some("{ \"b\": 2}")
        );
        assert_eq!(gone("{ \"a\": 1 }", "a")?.as_deref(), Some("{ }"));
        Ok(())
    }

    #[test]
    fn starts_a_file_and_refuses_what_it_cant_do() -> Result<()> {
        assert_eq!(set("", &path("a.b"), "1")?.0, "{\"a\": {\"b\": 1}}");
        assert_eq!(
            set("\u{feff}{\"a\":1}", &path("a"), "2")?.0,
            "\u{feff}{\"a\":2}"
        );
        assert!(set(FILE, &path("mods.A"), "1").is_err(), "a group");
        assert!(set(FILE, &path("v.x"), "1").is_err(), "not a group");
        assert!(set("[]", &path("a"), "1").is_err());
        assert!(set("{", &path("a"), "1").is_err());
        Ok(())
    }
}
