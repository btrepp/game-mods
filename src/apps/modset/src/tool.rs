//! Runs a tool from a package: a WebAssembly program that makes a file out of others. It's in a sandbox. All
//! it can reach is what's in `functions`, and it has a limit on work, memory and how much it makes.
//!
//! Docs, for who makes one: docs/modset/packages/tool.md

use crate::tool_files::{self, ToolFiles};
use anyhow::{Result, anyhow, bail};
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

pub struct Tool {
    module: Module,
    linker: Linker<Running>,
}

struct Running {
    files: ToolFiles,
    limits: StoreLimits,
    /// Why it stopped, if it said.
    why: Option<String>,
}

pub fn load(wasm: &[u8]) -> Result<Tool> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, wasm).map_err(|e| anyhow!("it isn't WebAssembly: {e}"))?;
    let linker = functions(&engine).map_err(|e| anyhow!("{e}"))?;
    Ok(Tool { module, linker })
}

/// Runs its `edit`, and gives back `made` with what it made in it. The inputs are numbered from 0.
pub fn edit(tool: &Tool, inputs: Vec<File>, made: File) -> Result<File> {
    let mut total = 0_u64;
    for input in &inputs {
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
        files: tool_files::open(inputs, made, most)?,
        limits,
        why: None,
    };
    let mut store = Store::new(tool.module.engine(), running);
    store.limiter(|running| &mut running.limits);
    let ran = store
        .set_fuel(STEPS.saturating_add(total))
        .and_then(|()| tool.linker.instantiate_and_start(&mut store, &tool.module))
        .and_then(|instance| call(&mut store, &instance));
    let Running { files, why, .. } = store.into_data();
    match (ran, why) {
        (Ok(()), _) => Ok(tool_files::made(files)),
        (Err(_), Some(why)) => bail!("{why}"),
        (Err(e), None) if e.as_trap_code() == Some(TrapCode::OutOfFuel) => {
            bail!("the tool takes too long")
        }
        (Err(e), None) => bail!("the tool broke: {e}"),
    }
}

fn call(store: &mut Store<Running>, instance: &Instance) -> Result<(), Error> {
    let edit = instance.get_typed_func::<(), ()>(&*store, "edit")?;
    edit.call(store, ())
}

/// Everything that a tool can ask for.
fn functions(engine: &Engine) -> Result<Linker<Running>, Error> {
    let mut all = Linker::new(engine);
    all.func_wrap(FROM, "size", |caller: Caller<Running>, input: u32| {
        tool_files::size(&caller.data().files, input).map_err(told)
    })?;
    all.func_wrap(FROM, "read", read)?;
    all.func_wrap(FROM, "write", write)?;
    all.func_wrap(
        FROM,
        "copy",
        |mut caller: Caller<Running>, input: u32, at: u64, len: u64| {
            tool_files::copy(&mut caller.data_mut().files, input, at, len).map_err(told)
        },
    )?;
    all.func_wrap(
        FROM,
        "crc32",
        |mut caller: Caller<Running>, input: u32, at: u64, len: u64| {
            charge(&mut caller, len)?;
            tool_files::crc32(&caller.data().files, input, at, len).map_err(told)
        },
    )?;
    all.func_wrap(FROM, "fail", fail)?;
    Ok(all)
}

fn read(mut caller: Caller<Running>, input: u32, at: u64, to: u32, len: u32) -> Result<(), Error> {
    charge(&mut caller, len.into())?;
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let to = range(to, len).and_then(|range| memory.get_mut(range));
    let to = to.ok_or_else(outside)?;
    tool_files::read(&running.files, input, at, to).map_err(told)
}

fn write(mut caller: Caller<Running>, from: u32, len: u32) -> Result<(), Error> {
    let (memory, running) = memory(&caller)?.data_and_store_mut(&mut caller);
    let from = range(from, len).and_then(|range| memory.get(range));
    tool_files::write(&mut running.files, from.ok_or_else(outside)?).map_err(told)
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
             (data (i32.const 0) \"no\\1b good\") (func (export \"edit\") {body}))"
        ))?)
    }

    fn run(functions: &str, body: &str) -> Result<Vec<u8>> {
        let mut input = tempfile::tempfile()?;
        input.write_all(b"0123456789")?;
        let tool = load(&wasm(functions, body)?)?;
        let mut made = edit(&tool, vec![input], tempfile::tempfile()?)?;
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
                    (call $copy (i32.const -1) (i64.const 9) (i64.const 3))";
        assert_eq!(run("copy size read write", body)?, b"2345678923333");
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
        assert!(edit(&nothing, Vec::new(), tempfile::tempfile()?).is_err());
        Ok(())
    }
}
