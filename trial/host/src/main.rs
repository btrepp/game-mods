#[path = "../../../src/apps/modset/src/bps.rs"]
mod bps;
use anyhow::{Context, Result, bail};
use std::time::Instant;
#[cfg(feature = "small")]
use wasmi as w;
#[cfg(all(feature = "fast", not(feature = "small")))]
use wasmtime as w;

#[cfg(any(feature = "small", feature = "fast"))]
fn boxed(tool: &[u8], inputs: &[&[u8]], fuel: u64, memory: usize) -> Result<Vec<u8>> {
    use w::{Config, Engine, Instance, Module, Store, StoreLimits, StoreLimitsBuilder};
    let mut config = Config::default();
    config.consume_fuel(true);
    #[cfg(feature = "small")]
    let engine = Engine::new(&config);
    #[cfg(not(feature = "small"))]
    let engine = Engine::new(&config)?;
    let t = Instant::now();
    let module = Module::new(&engine, tool)?;
    if let Some(import) = module.imports().next() {
        bail!("refused: it asks for {}.{}", import.module(), import.name());
    }
    let limits: StoreLimits = StoreLimitsBuilder::new().memory_size(memory).build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|limits| limits);
    store.set_fuel(fuel)?;
    #[cfg(feature = "small")]
    let it = Instance::new(&mut store, &module, &[])?;
    #[cfg(not(feature = "small"))]
    let it = Instance::new(&mut store, &module, &[])?;
    eprintln!("  load {:?}", t.elapsed());
    let mem = it.get_memory(&mut store, "memory").context("no memory")?;
    let input = it.get_typed_func::<u32, u32>(&mut store, "input");
    let input = input?;
    for bytes in inputs {
        let at = input.call(&mut store, bytes.len().try_into()?)?;
        mem.write(&mut store, at as usize, bytes)?;
    }
    let run = it.get_typed_func::<(), u32>(&mut store, "run")?;
    let failed = run.call(&mut store, ())?;
    let at = it.get_typed_func::<(), u32>(&mut store, "output")?.call(&mut store, ())?;
    let len = it.get_typed_func::<(), u32>(&mut store, "output_len")?.call(&mut store, ())?;
    let end = (at as usize).checked_add(len as usize).context("bad output")?;
    let out = mem.data(&store).get(at as usize..end).context("bad output")?.to_vec();
    eprintln!("  fuel used {:.2e}, box memory {} MB", (fuel - store.get_fuel()?) as f64, mem.data(&store).len() >> 20);
    if failed != 0 { bail!("the tool says: {}", String::from_utf8_lossy(&out)); }
    Ok(out)
}
fn number(mut n: usize) -> Vec<u8> {
    let mut out = vec![];
    loop { let x = (n & 0x7f) as u8; n >>= 7; if n == 0 { out.push(0x80 | x); return out; } out.push(x); n -= 1; }
}
/// Changes only the last four bytes.
fn small_patch(file: &[u8]) -> Vec<u8> {
    let n = file.len(); let mut new = file.to_vec(); new[n - 4..].copy_from_slice(b"TEST");
    let mut p = b"BPS1".to_vec();
    p.extend(number(n)); p.extend(number(n)); p.extend(number(0));
    p.extend(number((n - 4 - 1) << 2)); p.extend(number((4 - 1) << 2 | 1)); p.extend(b"TEST");
    p.extend(crc32fast::hash(file).to_le_bytes()); p.extend(crc32fast::hash(&new).to_le_bytes());
    let s = crc32fast::hash(&p); p.extend(s.to_le_bytes()); p
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let file = std::fs::read(&a[1])?;
    let patch = if a[2] == "-" { small_patch(&file) } else { std::fs::read(&a[2])? };
    let t = Instant::now();
    let native = bps::apply(&patch, &file).map_err(|e| e.to_string());
    let native_time = t.elapsed();
    println!("built in: {native_time:?}");
    #[cfg(any(feature = "small", feature = "fast"))]
    {
        let tool = std::fs::read(&a[0])?;
        let t = Instant::now();
        match boxed(&tool, &[&file, &patch], 500_000_000 + 50 * file.len() as u64, 64 << 20 | 3 * file.len()) {
            Ok(made) => println!("boxed:    {:?}, same: {}", t.elapsed(), native.as_ref() == Ok(&made)),
            Err(e) => println!("boxed:    {:?}, error: {e:#}   (built in: {:?})", t.elapsed(), native.as_ref().map(Vec::len)),
        }
    }
    Ok(())
}
