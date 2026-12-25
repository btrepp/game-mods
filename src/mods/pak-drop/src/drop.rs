//! Drops files from a pak.

use crate::footer::{self, Footer};
use crate::index;
use crate::names;
use anyhow::{Context, Result, bail};
use modset_tool::{Files, input, text};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Args {
    /// Files and folders in the pak.
    drop: Vec<String>,
}

pub fn edit(files: &mut impl Files) -> Result<()> {
    let args = text(files, "args")?;
    let args = serde_json::from_str(&args).context("in its args")?;
    let Args { drop: wanted } = args;
    if wanted.iter().any(|path| path.trim_matches('/').is_empty()) {
        bail!("drop has an empty path");
    }
    let pak = input(files, "file")?;
    let footer = footer::read(files, pak)?;
    let end = files.size(pak);
    let mut tail = vec![0; usize::try_from(end.saturating_sub(footer.index))?];
    files.read(pak, footer.index, &mut tail);
    let main = tail.get(..usize::try_from(footer.size)?);
    if main.map(index::sha1) != Some(footer.sha1) {
        bail!("the pak's index is damaged");
    }
    let index = index::read(&tail, footer.index, footer.size)?;
    let is_wanted = |file: &&names::File| wanted.iter().any(|path| is_in(&file.path, path));
    let dropped: Vec<i32> = names::files(&index.folders)
        .filter(is_wanted)
        .map(|file| file.entry)
        .collect();
    if dropped.is_empty() {
        files.copy(pak, 0, end);
        return Ok(());
    }
    let mut kept = names::files(&index.folders).filter(|file| !is_wanted(file));
    if let Some(file) = kept.find(|file| dropped.contains(&file.entry)) {
        bail!(
            "{} is the same as one to drop, and they can't be told apart",
            file.path
        );
    }
    let (new, size) = index::write(&index, &dropped, footer.index)?;
    let sha1 = index::sha1(new.get(..size).context("it's cut short")?);
    files.copy(pak, 0, footer.index);
    files.write(&new);
    files.write(&footer::write(&Footer {
        size: u64::try_from(size)?,
        sha1,
        ..footer
    }));
    Ok(())
}

/// Whether it's that file, or in that folder. Unreal doesn't mind capitals.
fn is_in(path: &str, folder: &str) -> bool {
    let (path, folder) = (path.to_lowercase(), folder.trim_matches('/').to_lowercase());
    let rest = path.strip_prefix(&folder);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use modset_tool::memory;

    fn word(text: &str) -> Vec<u8> {
        let len = i32::try_from(text.len().saturating_add(1)).unwrap_or_default();
        [&len.to_le_bytes(), text.as_bytes(), &[0]].concat()
    }

    /// The names, with which entry each is.
    fn folders(all: &[(&str, &[(&str, i32)])]) -> Vec<u8> {
        let count = |len: usize| i32::try_from(len).unwrap_or_default().to_le_bytes();
        let mut bytes = count(all.len()).to_vec();
        for (folder, files) in all {
            bytes.extend([word(folder), count(files.len()).to_vec()].concat());
            for (file, entry) in *files {
                bytes.extend([word(file), entry.to_le_bytes().to_vec()].concat());
            }
        }
        bytes
    }

    fn pak() -> Result<Vec<u8>> {
        let names = folders(&[
            ("/", &[("Registry.bin", 0)]),
            ("Content/", &[("A", 12), ("B", 24)]),
        ]);
        let mut hashes = 3_i32.to_le_bytes().to_vec();
        for entry in [24_i32, 0, 12] {
            hashes.extend([[9; 8].as_slice(), &entry.to_le_bytes()].concat());
        }
        // It keeps the name of one of them.
        hashes.extend(folders(&[("Content/", &[("A", 12)])]));
        let mount = word("../../../Game/");
        let index = index::made_of(&mount, &names, &hashes, b"entries")?;
        let data = b"the data".to_vec();
        let at = u64::try_from(data.len())?;
        let (index, size) = index::write(&index, &[], at)?;
        let sum = index::sha1(index.get(..size).unwrap_or_default());
        let footer = [
            [0; 17].as_slice(),
            &0x5A6F_12E1_i32.to_le_bytes(),
            &11_i32.to_le_bytes(),
            &at.to_le_bytes(),
            &u64::try_from(size)?.to_le_bytes(),
            &sum,
            &[0; 160],
        ];
        Ok([data, index, footer.concat()].concat())
    }

    fn dropped(pak: &[u8], with: &str) -> Result<Vec<u8>> {
        let mut files = memory(&[("file", pak), ("args", with.as_bytes())]);
        edit(&mut files)?;
        Ok(files.made)
    }

    fn left(pak: &[u8]) -> Result<Vec<String>> {
        let files = memory(&[("file", pak)]);
        let footer = footer::read(&files, input(&files, "file")?)?;
        let tail = pak.get(usize::try_from(footer.index)?..);
        let index = index::read(tail.context("cut short")?, footer.index, footer.size)?;
        Ok(names::files(&index.folders)
            .map(|file| file.path.clone())
            .collect())
    }

    #[test]
    fn drops_files_and_folders() -> Result<()> {
        let pak = pak()?;
        assert_eq!(
            left(&pak)?,
            ["Game/Registry.bin", "Game/Content/A", "Game/Content/B"]
        );
        for (with, after) in [
            (
                r#"{"drop": ["game/registry.BIN"]}"#,
                vec!["Game/Content/A", "Game/Content/B"],
            ),
            (
                r#"{"drop": ["Game/Content/A"]}"#,
                vec!["Game/Registry.bin", "Game/Content/B"],
            ),
            (r#"{"drop": ["Game/Content/"]}"#, vec!["Game/Registry.bin"]),
        ] {
            let once = dropped(&pak, with)?;
            assert_eq!(left(&once)?, after, "{with}");
            assert!(once.starts_with(b"the data"));
            assert_eq!(dropped(&once, with)?, once, "again changes nothing");
        }
        assert_eq!(
            dropped(&pak, r#"{"drop": ["Game/Cont", "Content/A"]}"#)?,
            pak
        );
        Ok(())
    }

    #[test]
    fn the_order_makes_no_difference() -> Result<()> {
        let (a, b) = (
            r#"{"drop": ["Game/Content/A"]}"#,
            r#"{"drop": ["Game/Registry.bin"]}"#,
        );
        let one = dropped(&dropped(&pak()?, a)?, b)?;
        assert_eq!(one, dropped(&dropped(&pak()?, b)?, a)?);
        Ok(())
    }

    #[test]
    fn refuses_what_it_doesnt_know() -> Result<()> {
        let pak = pak()?;
        let with = r#"{"drop": ["Game/Content/A"]}"#;
        for bad in [
            r#"{"drop": "Game"}"#,
            r#"{"drop": ["/"]}"#,
            r#"{"drop": [], "add": []}"#,
            "{}",
        ] {
            assert!(dropped(&pak, bad).is_err(), "{bad}");
        }
        assert!(dropped(b"PK", with).is_err());
        // Anything after the data, except the key's ID, and names of compression methods.
        let end = pak.len().saturating_sub(221);
        let checked = (8..end).chain(end.saturating_add(16)..end.saturating_add(61));
        for at in checked {
            let mut bad = pak.clone();
            if let Some(byte) = bad.get_mut(at) {
                *byte ^= 1;
            }
            assert!(dropped(&bad, with).is_err(), "byte {at}");
        }
        Ok(())
    }
}
