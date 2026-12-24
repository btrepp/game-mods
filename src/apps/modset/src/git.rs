//! Reads single files from git repos over HTTPS, without git itself, or any host's own ways.
//! This is git's protocol, version 2: <https://git-scm.com/docs/protocol-v2>.

use crate::git_folder::GitFolder;
use crate::git_object::{self, Kind, ObjectId};
use crate::link::Link;
use crate::manifest;
use crate::pkt_line::{self, DELIMITER, FLUSH, line};
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::io::Read;

const SERVICE: &str = "git-upload-pack";
const MAX_REPLY: u64 = 64 << 20;

/// The repo's server, with a connection that stays open.
struct Remote {
    agent: ureq::Agent,
    /// After any redirects.
    url: String,
}

/// The newest commit in the default branch.
pub fn newest(package: &GitFolder) -> Result<ObjectId> {
    let find = || {
        let remote = connect(package.repo())?;
        let reply = ask(&remote, "ls-refs", &["ref-prefix HEAD"])?;
        let lines = pkt_line::lines(&reply)?;
        let head = lines
            .iter()
            .filter_map(|line| std::str::from_utf8(line).ok())
            .find_map(|line| line.trim_end().strip_suffix(" HEAD"));
        head.context("it has no default branch")?
            .to_owned()
            .try_into()
    };
    find().with_context(|| format!("asking for {}: is it there, and public?", package.repo()))
}

/// The package's `modset.toml`, as it is in a commit.
pub fn manifest(package: &GitFolder, commit: &ObjectId) -> Result<Vec<u8>> {
    let read = || {
        let remote = connect(package.repo())?;
        let mut id = git_object::tree(&object(&remote, commit, Kind::Commit)?)?;
        let folders = package.folder().as_str().split('/');
        let folders = folders.filter(|_| *package.folder() != RelPath::folder());
        for name in folders.chain([manifest::FILE]) {
            let folder = object(&remote, &id, Kind::Tree)?;
            id = git_object::entry(&folder, name)?
                .with_context(|| format!("there's no {name} there"))?;
        }
        object(&remote, &id, Kind::Blob)
    };
    read().with_context(|| format!("reading {package} at {commit}"))
}

fn connect(repo: &Link) -> Result<Remote> {
    let ending = format!("/info/refs?service={SERVICE}");
    let agent = ureq::agent();
    let reply = agent
        .get(&format!("{repo}{ending}"))
        .set("User-Agent", "modset")
        .set("Git-Protocol", "version=2")
        .call()?;
    let url = reply.get_url().to_owned();
    let mut bytes = Vec::new();
    reply
        .into_reader()
        .take(MAX_REPLY)
        .read_to_end(&mut bytes)?;
    let lines = pkt_line::lines(&bytes).context("it isn't a git repo")?;
    let filters = |line: &&[u8]| {
        let line = String::from_utf8_lossy(line);
        let fetch = line.trim_end().strip_prefix("fetch=");
        fetch.is_some_and(|can| can.split(' ').any(|can| can == "filter"))
    };
    if !lines.iter().any(filters) {
        bail!("its server can't send only part of a repo");
    }
    let url = url.strip_suffix(&ending);
    let url = url.context("it sent us somewhere else")?.to_owned();
    Ok(Remote { agent, url })
}

/// Only this one, and not what it refers to.
fn object(remote: &Remote, id: &ObjectId, kind: Kind) -> Result<Vec<u8>> {
    let want = format!("want {id}");
    let args = [&want, "deepen 1", "filter tree:0", "ofs-delta", "done"];
    let reply = ask(remote, "fetch", &args)?;
    let lines = pkt_line::lines(&reply)?;
    let packed = lines.iter().skip_while(|line| **line != b"packfile\n");
    let mut pack = Vec::new();
    for line in packed.skip(1) {
        match line.split_first() {
            Some((1, part)) => pack.extend_from_slice(part),
            Some((3, error)) => bail!("{}", String::from_utf8_lossy(error)),
            Some(_) | None => {} // how far it is
        }
    }
    let (got, bytes) = git_object::in_pack(&pack, id)?;
    if got != kind {
        bail!("{id} is a {got:?}, not a {kind:?}");
    }
    Ok(bytes)
}

fn ask(remote: &Remote, command: &str, args: &[&str]) -> Result<Vec<u8>> {
    let args: String = args.iter().map(|arg| line(arg)).collect();
    let message = format!(
        "{}{DELIMITER}{args}{FLUSH}",
        line(&format!("command={command}"))
    );
    let reply = remote
        .agent
        .post(&format!("{}/{SERVICE}", remote.url))
        .set("User-Agent", "modset")
        .set("Git-Protocol", "version=2")
        .set("Content-Type", &format!("application/x-{SERVICE}-request"))
        .send_string(&message)?;
    let mut bytes = Vec::new();
    reply
        .into_reader()
        .take(MAX_REPLY)
        .read_to_end(&mut bytes)?;
    if let Some(error) = pkt_line::lines(&bytes)?
        .first()
        .and_then(|line| line.strip_prefix(b"ERR "))
    {
        bail!("the server says: {}", String::from_utf8_lossy(error));
    }
    Ok(bytes)
}
