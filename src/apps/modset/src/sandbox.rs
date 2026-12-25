//! Runs a tool from a package: a WebAssembly program that makes a file out of others. It's in a sandbox. All
//! it can reach is what's in `functions`, and it has a limit on work, memory and how much it makes.
//!
//! Docs, for who makes one: docs/modset/packages/tool.md

use crate::sandbox_files::{self, Files};
use anyhow::{Context, Result, anyhow, bail};
use std::fs::File;
use wasmi::{
    Caller, Config, Engine, Error, Extern, Instance, Linker, Memory, Module, Store, StoreLimits,
    StoreLimitsBuilder, TrapCode,
};

/// Where a tool gets its functions from.
const FROM: &str = "modset";

/// Steps it can take, on top of one for each byte of its inputs. Tests don't wait for all that.
const STEPS: u64 = if cfg!(test) { 1_000_000 } else { 500_000_000 };
/// Bytes that modset reads for it, for the price of a step.
const BYTES_A_STEP: u64 = 16;
const MEMORY: usize = 64 << 20;
const TABLE: usize = 1 << 16;
/// How big a result can be: this, and this many times its inputs.
const MOST: u64 = 1 << 30;
const MOST_TIMES: u64 = 4;
/// The longest reason to stop, in bytes.
const REASON: u32 = 1000;
/// The longest note, in bytes.
const NOTE: usize = 1 << 20;

/// What it can have functions for: changing a file, and taking that back.
pub const EDIT: &str = "edit";
pub const UNDO: &str = "undo";

pub struct Program {
    module: Module,
    linker: Linker<Running>,
}

struct Running {
    files: Files,
    limits: StoreLimits,
    /// For undoing it, in UTF-8.
    note: Vec<u8>,
    /// Why it stopped, if it said.
    why: Option<String>,
}

pub fn load(wasm: &[u8]) -> Result<Program> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, wasm).map_err(|e| anyhow!("it isn't WebAssembly: {e}"))?;
    let linker = functions(&engine).map_err(|e| anyhow!("{e}"))?;
    Ok(Program { module, linker })
}

pub fn has(program: &Program, job: &str) -> bool {
    program.module.exports().any(|export| export.name() == job)
}

/// Does one of its jobs, and gives back `made` with what it made in it, and its note. The inputs have
/// names, and the first is the file to change.
pub fn run(
    program: &Program,
    job: &str,
    inputs: Vec<(String, File)>,
    made: File,
) -> Result<(File, String)> {
    let mut total = 0_u64;
    for (_, input) in &inputs {
        total = total.saturating_add(input.metadata()?.len());
    }
    let most = total.saturating_mul(MOST_TIMES).saturating_add(MOST);
    let limits = StoreLimitsBuilder::new()
        .memory_size(MEMORY)
        .memories(1)
        .table_elements(TABLE)
        .tables(1)
        .build();
    let running = Running {
        files: sandbox_files::open(inputs, made, most)?,
        limits,
        note: Vec::new(),
        why: None,
    };
    let mut store = Store::new(program.module.engine(), running);
    store.limiter(|running| &mut running.limits);
    let ran = store
        .set_fuel(STEPS.saturating_add(total))
        .and_then(|()| {
            program
                .linker
                .instantiate_and_start(&mut store, &program.module)
        })
        .and_then(|instance| call(&mut store, &instance, job));
    let Running {
        files, note, why, ..
    } = store.into_data();
    match (ran, why) {
        (Ok(()), _) => {
            // It's likely misspelled. One that undoes gets nothing from a mod.
            if let Some(name) = sandbox_files::unused(&files).filter(|_| job == EDIT) {
                bail!("the tool has no use for {name}");
            }
            let note = String::from_utf8(note).context("its note isn't UTF-8")?;
            Ok((sandbox_files::made(files), note))
        }
        (Err(_), Some(why)) => bail!("{why}"),
        (Err(e), None) if e.as_trap_code() == Some(TrapCode::OutOfFuel) => {
            bail!("the tool takes too long")
        }
        (Err(e), None) => bail!("the tool broke: {e}"),
    }
}

fn call(store: &mut Store<Running>, instance: &Instance, job: &str) -> Result<(), Error> {
    let job = instance.get_typed_func::<(), ()>(&*store, job)?;
    job.call(store, ())
}

/// Everything that a tool can ask for.
fn functions(engine: &Engine) -> Result<Linker<Running>, Error> {
    let mut all = Linker::new(engine);
    all.func_wrap(FROM, "input", input)?;
    all.func_wrap(FROM, "size", |caller: Caller<Running>, input: u32| {
        sandbox_files::size(&caller.data().files, input).map_err(told)
    })?;
    all.func_wrap(FROM, "read", read)?;
    all.func_wrap(FROM, "write", write)?;
    all.func_wrap(
        FROM,
        "copy",
        |mut caller: Caller<Running>, input: u32, at: u64, len: u64| {
            sandbox_files::copy(&mut caller.data_mut().files, input, at, len).map_err(told)
        },
    )?;
    all.func_wrap(
        FROM,
        "crc32",
        |mut caller: Caller<Running>, input: u32, at: u64, len: u64| {
            charge(&mut caller, len)?;
            sandbox_files::crc32(&caller.data().files, input, at, len).map_err(told)
        },
    )?;
    all.func_wrap(FROM, "note", note)?;
    all.func_wrap(FROM, "fail", fail)?;
    Ok(all)
}

/// Below zero if there's none by that name.
fn input(mut caller: Caller<Running>, name: u32, len: u32) -> Result<i32, Error> {
    charge(&mut caller, len.into())?;
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let name = range(name, len).and_then(|range| memory.get(range));
    let number = sandbox_files::number(&mut running.files, name.ok_or_else(outside)?);
    Ok(number.and_then(|n| i32::try_from(n).ok()).unwrap_or(-1))
}

fn read(mut caller: Caller<Running>, input: u32, at: u64, to: u32, len: u32) -> Result<(), Error> {
    charge(&mut caller, len.into())?;
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let to = range(to, len).and_then(|range| memory.get_mut(range));
    let to = to.ok_or_else(outside)?;
    sandbox_files::read(&running.files, input, at, to).map_err(told)
}

fn write(mut caller: Caller<Running>, from: u32, len: u32) -> Result<(), Error> {
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let from = range(from, len).and_then(|range| memory.get(range));
    sandbox_files::write(&mut running.files, from.ok_or_else(outside)?).map_err(told)
}

fn note(mut caller: Caller<Running>, from: u32, len: u32) -> Result<(), Error> {
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let from = range(from, len).and_then(|range| memory.get(range));
    running.note.extend(from.ok_or_else(outside)?);
    if running.note.len() > NOTE {
        return Err(Error::new("its note is too long"));
    }
    Ok(())
}

/// Always an error, as it stops the tool.
fn fail(mut caller: Caller<Running>, why: u32, len: u32) -> Result<(), Error> {
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let why = range(why, len.min(REASON)).and_then(|range| memory.get(range));
    let why = String::from_utf8_lossy(why.ok_or_else(outside)?);
    // It ends up in a terminal, which could take more than text from it.
    running.why = Some(why.chars().filter(|c| !c.is_control()).collect());
    Err(Error::new("it stopped"))
}

/// Work that modset does for a tool counts as the tool's, or it could ask for it forever.
fn charge(caller: &mut Caller<Running>, bytes: u64) -> Result<(), Error> {
    let steps = bytes.checked_div(BYTES_A_STEP).unwrap_or(bytes);
    match caller.get_fuel()?.checked_sub(steps) {
        Some(left) => caller.set_fuel(left),
        None => Err(TrapCode::OutOfFuel.into()),
    }
}

fn memory(caller: &Caller<Running>) -> Result<Memory, Error> {
    let memory = caller.get_export("memory").and_then(Extern::into_memory);
    memory.ok_or_else(|| Error::new("it has no memory"))
}

fn range(at: u32, len: u32) -> Option<std::ops::Range<usize>> {
    let at = usize::try_from(at).ok()?;
    Some(at..at.checked_add(usize::try_from(len).ok()?)?)
}

fn outside() -> Error {
    Error::new("it's outside its memory")
}

fn told(error: anyhow::Error) -> Error {
    Error::new(format!("{error:#}"))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::{Read as _, Seek as _, Write as _};

    /// A tool that does this, given the functions it asks for.
    pub fn wasm(functions: &str, body: &str) -> Result<Vec<u8>> {
        let imports: String = functions
            .split_whitespace()
            .map(|name| {
                let params = match name {
                    "input" => "(param i32 i32) (result i32)",
                    "size" => "(param i32) (result i64)",
                    "read" => "(param i32 i64 i32 i32)",
                    "copy" => "(param i32 i64 i64)",
                    "crc32" => "(param i32 i64 i64) (result i32)",
                    _ => "(param i32 i32)",
                };
                format!("(import \"modset\" \"{name}\" (func ${name} {params}))")
            })
            .collect();
        Ok(wat::parse_str(format!(
            "(module {imports} (memory (export \"memory\") 1)
             (data (i32.const 0) \"no\\1b goodwith.aargsmade\") (func (export \"edit\") {body}))"
        ))?)
    }

    fn run(functions: &str, body: &str) -> Result<Vec<u8>> {
        let mut input = tempfile::tempfile()?;
        input.write_all(b"0123456789")?;
        let tool = load(&wasm(functions, body)?)?;
        let (mut made, _) = super::run(
            &tool,
            EDIT,
            vec![("file".to_owned(), input)],
            tempfile::tempfile()?,
        )?;
        let mut bytes = Vec::new();
        made.rewind()?;
        made.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn error(functions: &str, body: &str) -> String {
        run(functions, body)
            .err()
            .map(|e| format!("{e:#}"))
            .unwrap_or_default()
    }

    #[test]
    fn makes_a_file() -> Result<()> {
        let body = "(call $copy (i32.const 0) (i64.const 2) (i64.sub (call $size (i32.const 0)) (i64.const 2)))
                    (call $read (i32.const 0) (i64.const 1) (i32.const 100) (i32.const 3))
                    (call $write (i32.const 101) (i32.const 2))
                    (call $copy (call $input (i32.const 18) (i32.const 4)) (i64.const 9) (i64.const 3))
                    (if (i32.ne (call $input (i32.const 8) (i32.const 6)) (i32.const -1)) (then unreachable))";
        assert_eq!(run("copy size read write input", body)?, b"2345678923333");
        Ok(())
    }

    #[test]
    fn takes_a_note() -> Result<()> {
        let body =
            "(call $note (i32.const 5) (i32.const 2)) (call $note (i32.const 6) (i32.const 2))";
        let tool = load(&wasm("note", body)?)?;
        let note = super::run(&tool, EDIT, Vec::new(), tempfile::tempfile()?)?.1;
        assert_eq!(note, "oood");
        assert!(!has(&tool, UNDO));
        let endless = "(loop $on (call $note (i32.const 0) (i32.const 60000)) (br $on))";
        assert!(error("note", endless).contains("too long"));
        Ok(())
    }

    #[test]
    fn says_why_it_stopped() {
        assert_eq!(
            error("fail", "(call $fail (i32.const 0) (i32.const 8))"),
            "no good"
        );
        let past = error(
            "copy",
            "(call $copy (i32.const 0) (i64.const 9) (i64.const 2))",
        );
        assert!(past.contains("past the end"), "{past}");
        let outside = error("write", "(call $write (i32.const 65530) (i32.const 10))");
        assert!(outside.contains("outside its memory"), "{outside}");
        assert!(error("", "unreachable").contains("broke"));
    }

    #[test]
    fn has_limits() {
        assert!(error("", "(loop $on (br $on))").contains("too long"));
        let sum =
            "(loop $on (drop (call $crc32 (i32.const 0) (i64.const 0) (i64.const 10))) (br $on))";
        assert!(error("crc32", sum).contains("too long"));
        let read = "(loop $on (call $read (i32.const 0) (i64.const 0) (i32.const 0) (i32.const 10)) (br $on))";
        assert!(error("read", read).contains("too long"));
        // Memory that it can't have, it's told about.
        let grow = "(if (i32.ne (memory.grow (i32.const 2000)) (i32.const -1)) (then unreachable))";
        assert_eq!(error("", grow), "");
    }

    #[test]
    fn only_gets_what_modset_has() -> Result<()> {
        assert!(error("open_a_file", "").contains("open_a_file"));
        assert!(load(b"MZ").is_err());
        let nothing = load(&wat::parse_str("(module)")?)?;
        assert!(!has(&nothing, EDIT));
        assert!(super::run(&nothing, EDIT, Vec::new(), tempfile::tempfile()?).is_err());
        Ok(())
    }
}
