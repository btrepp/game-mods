//! Reads single files from git repos over HTTPS, without git itself, or any host's own ways.
//! This is git's protocol, version 2: <https://git-scm.com/docs/protocol-v2>.

use crate::definition::{self, File};
use crate::dirs;
use crate::git_folder::GitFolder;
use crate::git_object::{self, Entry, Kind, Mode, ObjectId};
use crate::git_pack;
use crate::link::Link;
use crate::moment::{self, Moment};
use crate::pkt_line::{self, DELIMITER, FLUSH, line};
use crate::rel_path::RelPath;
use anyhow::{Context, Result, bail};
use std::cell::OnceCell;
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

/// A repo to read from, which is only asked for what modset doesn't have yet.
pub struct Repo {
    link: Link,
    remote: OnceCell<Remote>,
}

impl Repo {
    pub fn new(link: &Link) -> Self {
        Self {
            link: link.clone(),
            remote: OnceCell::new(),
        }
    }
}

/// The files that say what the package is, as they are in a commit.
pub fn definition(package: &GitFolder, commit: &ObjectId) -> Result<Vec<(File, Vec<u8>)>> {
    let read = || -> Result<_> {
        let repo = Repo::new(package.repo());
        let top = folder(&repo, package, commit)?;
        let mut files = Vec::new();
        for (name, entry) in entries(&repo, &top)? {
            if let Some(kind) = definition::called(&name) {
                files.push((kind, file(&repo, &entry.id)?));
            }
        }
        Ok(files)
    };
    read().with_context(|| format!("reading {package} at {commit}"))
}

/// When a commit was made.
pub fn date(package: &GitFolder, commit: &ObjectId) -> Result<Moment> {
    let commit = object(&Repo::new(package.repo()), commit, Kind::Commit)?;
    moment::of_unix(git_object::time(&commit)?)
}

/// The package's folder in a commit.
pub fn folder(repo: &Repo, package: &GitFolder, commit: &ObjectId) -> Result<ObjectId> {
    let top = git_object::tree(&object(repo, commit, Kind::Commit)?)?;
    Ok(find(repo, &top, package.folder())?.id)
}

/// What's at `path` in a folder.
pub fn find(repo: &Repo, top: &ObjectId, path: &RelPath) -> Result<Entry> {
    let mut found = Entry {
        mode: Mode::Folder,
        id: top.clone(),
    };
    for name in path.as_str().split('/').filter(|name| !name.is_empty()) {
        let inside = entries(repo, &found.id)?;
        let entry = inside.into_iter().find(|(entry, _)| entry == name);
        found = entry.with_context(|| format!("there's no {name} there"))?.1;
    }
    Ok(found)
}

pub fn entries(repo: &Repo, folder: &ObjectId) -> Result<Vec<(String, Entry)>> {
    git_object::entries(&object(repo, folder, Kind::Tree)?)
}

pub fn file(repo: &Repo, id: &ObjectId) -> Result<Vec<u8>> {
    object(repo, id, Kind::Blob)
}

/// From the cache, or else the repo.
fn object(repo: &Repo, id: &ObjectId, kind: Kind) -> Result<Vec<u8>> {
    let cached = dirs::cache()?.join(id.to_string());
    if let Ok(bytes) = std::fs::read(&cached)
        && git_object::name(kind, &bytes)? == *id
    {
        return Ok(bytes);
    }
    let bytes = fetch(repo, id, kind)?;
    keep(id, &bytes)?;
    Ok(bytes)
}

/// Puts an object in the cache.
pub fn keep(id: &ObjectId, bytes: &[u8]) -> Result<()> {
    let cache = dirs::cache()?;
    std::fs::create_dir_all(&cache)?;
    let file = cache.join(id.to_string());
    std::fs::write(&file, bytes).with_context(|| format!("writing {}", file.display()))
}

fn remote(repo: &Repo) -> Result<&Remote> {
    match repo.remote.get() {
        Some(remote) => Ok(remote),
        None => {
            let remote = connect(&repo.link)?;
            Ok(repo.remote.get_or_init(|| remote))
        }
    }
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
fn fetch(repo: &Repo, id: &ObjectId, kind: Kind) -> Result<Vec<u8>> {
    let want = format!("want {id}");
    let pack = pack(repo, &[&want, "deepen 1", "filter tree:0", "done"])?;
    let objects = git_pack::objects(&pack).with_context(|| format!("asking for {id}"))?;
    let found = objects.into_iter().find(|object| object.id == *id);
    let found = found.with_context(|| format!("asked for {id}, but the server sent another"))?;
    if found.kind != kind {
        bail!("{id} is a {:?}, not a {kind:?}", found.kind);
    }
    Ok(found.bytes)
}

/// What the server sends for a `fetch` with these arguments.
pub fn pack(repo: &Repo, args: &[&str]) -> Result<Vec<u8>> {
    let reply = ask(remote(repo)?, "fetch", args)?;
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
    Ok(pack)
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
