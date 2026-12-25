//! Tools: packages that edit files for others. Settings need them again to take a setting back, when
//! the package may be long gone, so modset keeps those.

use crate::archive;
use crate::chain::Request;
use crate::collect;
use crate::content::{self, Content};
use crate::digest::{self, Digest};
use crate::dirs;
use crate::game_dir;
use crate::manifest::{Package, Source};
use crate::own_files;
use crate::package_id::PackageId;
use crate::platform::Platform;
use crate::rel_path::RelPath;
use crate::resolve::Packages;
use crate::sandbox::{self, Program};
use crate::takes;
use crate::unpack::Archive;
use anyhow::{Context, Result, bail};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::rc::Rc;

pub trait Editor {
    /// The file with the request done, and a note for undoing it.
    fn edit(&self, file: &Content, request: &Request) -> Result<(Content, String)>;
    /// The file without what was done, as far as nobody changed that since.
    fn undo(&self, file: &Content, note: &str) -> Result<Content>;
    fn can_undo(&self) -> bool;
}

#[derive(Clone)]
pub struct Tool {
    /// For messages.
    pub name: String,
    pub sha256: Digest,
    /// Its WebAssembly.
    pub program: Rc<Vec<u8>>,
    pub editor: Rc<dyn Editor>,
}

/// Those that were needed so far.
#[derive(Default)]
pub struct Tools(BTreeMap<PackageId, Tool>);

pub fn find(tools: &mut Tools, packages: &Packages, id: &PackageId) -> Result<Tool> {
    if let Some(tool) = tools.0.get(id) {
        return Ok(tool.clone());
    }
    let package = packages.get(id).context("the tool isn't there");
    let tool = package
        .and_then(program)
        .and_then(|program| load(id.to_string(), program));
    let tool = tool.with_context(|| id.to_string())?;
    tools.0.insert(id.clone(), tool.clone());
    Ok(tool)
}

/// Whether a tool has all that a mod gives it.
pub fn check<'a>(
    packages: &Packages,
    id: &PackageId,
    args: impl IntoIterator<Item = &'a String>,
    with: impl IntoIterator<Item = &'a String>,
) -> Result<()> {
    let tool = packages.get(id).and_then(|p| p.manifest.tool.as_ref());
    match tool {
        Some(tool) => takes::check(&id.to_string(), &tool.takes, args, with),
        // `find` says so.
        None => Ok(()),
    }
}

fn program(package: &Package) -> Result<Vec<u8>> {
    let program = package.manifest.tool.as_ref();
    let program = program.context("it isn't a tool: its modset.toml has no tool = \"…\"")?;
    // It's the same for every build of the game.
    let any = package.manifest.platforms.get(&Platform::Any);
    let source = any.and_then(|any| any.source.as_ref());
    content::into_bytes(match source {
        Some(source) => from(source, &program.path)?,
        None => own_files::one(package, &program.path)?,
    })
}

fn from(source: &Source, path: &RelPath) -> Result<Content> {
    let archive = Archive::new(collect::archive(source, None)?);
    let same = BTreeMap::from([(path.clone(), path.clone())]);
    let picked = archive::pick(&archive, &RelPath::folder(), &same)?;
    let file = picked.into_iter().find(|file| file.path == *path);
    Ok(file.with_context(|| format!("{path} is a folder"))?.content)
}

fn load(name: String, program: Vec<u8>) -> Result<Tool> {
    Ok(Tool {
        name,
        sha256: digest::of(&program),
        editor: Rc::new(sandbox::load(&program)?),
        program: Rc::new(program),
    })
}

/// One that modset kept.
pub fn kept(sha256: &Digest) -> Result<Tool> {
    let file = file(sha256)?;
    let program = std::fs::read(&file)
        .with_context(|| format!("undoing settings needs {}", file.display()))?;
    if digest::of(&program) != *sha256 {
        bail!("{} is damaged", file.display());
    }
    load(sha256.to_string(), program)
}

pub fn keep(tool: &Tool) -> Result<()> {
    let file = file(&tool.sha256)?;
    if file.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(dirs::tools()?)?;
    game_dir::replace(&file, tool.program.to_vec())
}

fn file(sha256: &Digest) -> Result<PathBuf> {
    Ok(dirs::tools()?.join(format!("{sha256}.wasm")))
}

impl Editor for Program {
    fn edit(&self, file: &Content, request: &Request) -> Result<(Content, String)> {
        run(self, sandbox::EDIT, file, request)
    }

    fn undo(&self, file: &Content, note: &str) -> Result<Content> {
        let note = Content::Here(note.as_bytes().to_vec());
        let note = Request::from([("note".to_owned(), note)]);
        Ok(run(self, sandbox::UNDO, file, &note)?.0)
    }

    fn can_undo(&self) -> bool {
        sandbox::has(self, sandbox::UNDO)
    }
}

fn run(program: &Program, job: &str, file: &Content, with: &Request) -> Result<(Content, String)> {
    let temporary = dirs::temporary()?;
    let mut inputs = vec![("file".to_owned(), content::open(file, &temporary)?)];
    for (name, content) in with {
        inputs.push((name.clone(), content::open(content, &temporary)?));
    }
    let made = tempfile::tempfile_in(&temporary)?;
    let (made, note) = sandbox::run(program, job, inputs, made)?;
    Ok((content::of_temporary(made)?, note))
}
