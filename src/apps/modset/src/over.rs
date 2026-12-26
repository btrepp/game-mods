//! Which package's file is used if several install the same one: the set has to say.

use crate::choice::Choices;
use crate::collect::{Collected, Wanted, WantedFiles};
use crate::dest::Dest;
use crate::package_id::PackageId;
use anyhow::{Result, bail};
use std::collections::BTreeMap;

/// The package whose files are used, and the one whose aren't → those files.
pub type Replaced = BTreeMap<(PackageId, PackageId), Vec<Dest>>;

/// A package's file. `path` is as that package spells it.
pub struct Claim<'a> {
    pub by: &'a PackageId,
    pub path: Dest,
    pub file: Wanted,
}

pub fn settle(claims: BTreeMap<Dest, Vec<Claim>>, choices: &Choices) -> Result<Collected> {
    let (mut wanted, mut replaced) = (WantedFiles::new(), Replaced::new());
    for (path, claims) in claims {
        let ids: Vec<&PackageId> = claims.iter().map(|claim| claim.by).collect();
        let winner = winner(&path, &ids, choices)?;
        for claim in claims {
            if claim.by == winner {
                wanted.insert(claim.path, claim.file);
            } else {
                let pair = (winner.clone(), claim.by.clone());
                replaced.entry(pair).or_default().push(claim.path);
            }
        }
    }
    Ok(Collected { wanted, replaced })
}

/// The only one that no other here goes over.
fn winner<'a>(path: &Dest, ids: &[&'a PackageId], choices: &Choices) -> Result<&'a PackageId> {
    let is_over = |by: &PackageId, id: &PackageId| {
        choices
            .get(by)
            .is_some_and(|choice| choice.over.contains(id))
    };
    let on_top: Vec<&PackageId> = ids
        .iter()
        .filter(|id| !ids.iter().any(|by| is_over(by, id)))
        .copied()
        .collect();
    match on_top.as_slice() {
        [one] => Ok(one),
        [one, other, ..] => bail!(
            "{one} and {other} both install {path}\n\
             to use the first one's, put this under [override] in your set, or swap them:\n  \
             \"{one}\".over = [\"{other}\"]"
        ),
        [] => {
            let all: Vec<String> = ids.iter().map(ToString::to_string).collect();
            bail!(
                "{} all install {path}, and your set has each go over another",
                all.join(" and ")
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::collect::Kind;
    use crate::content::{self, Content};
    use crate::digest;

    /// Whose file is used, if all of these have it.
    fn used(names: &[&str], choices: &str) -> Result<(String, usize)> {
        let ids = names
            .iter()
            .map(|name| format!("git+https://t/r#{name}").try_into())
            .collect::<Result<Vec<PackageId>>>()?;
        let path = Dest::try_from("a.dll".to_owned())?;
        let claim = |id| Claim {
            by: id,
            path: path.clone(),
            file: Wanted {
                over: None,
                kind: Kind::Shipped,
                executable: false,
                sha256: digest::of(b""),
                content: Content::Here(PackageId::to_string(id).into_bytes()),
            },
        };
        let claims = BTreeMap::from([(path.clone(), ids.iter().map(claim).collect())]);
        let Collected { wanted, replaced } = settle(claims, &toml::from_str(choices)?)?;
        let file = wanted.get(&path).map(|file| file.content.clone());
        let file = file.map(content::into_bytes).transpose()?;
        Ok((String::from_utf8(file.unwrap_or_default())?, replaced.len()))
    }

    #[test]
    fn the_set_says_whose() -> Result<()> {
        let (a_b, b_a) = (
            "'git+https://t/r#a'.over = ['git+https://t/r#b']\n",
            "'git+https://t/r#b'.over = ['git+https://t/r#a']\n",
        );
        let b_c = "'git+https://t/r#b'.over = ['git+https://t/r#c']\n";
        let is = |name: &str, others| (format!("git+https://t/r#{name}"), others);
        assert_eq!(used(&["a"], "")?, is("a", 0));
        assert_eq!(used(&["a", "b"], a_b)?, is("a", 1));
        assert_eq!(used(&["a", "b"], b_a)?, is("b", 1));
        assert_eq!(used(&["a", "b", "c"], &[a_b, b_c].concat())?, is("a", 2));
        assert!(used(&["a", "b"], "").is_err(), "it doesn't say");
        assert!(used(&["a", "b", "c"], a_b).is_err(), "not about c");
        assert!(used(&["a", "b"], &[a_b, b_a].concat()).is_err(), "a loop");
        Ok(())
    }
}
