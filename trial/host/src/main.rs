//! What modset would do for a tool. Files stay files: the tool says what goes where.
#[path = "../../../src/apps/modset/src/bps.rs"]
mod bps;
use anyhow::{Context, Result, bail};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::FileExt;
use std::path::Path;
use std::time::Instant;
use wasmi::{Caller, Config, Engine, Error, Extern, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

const MADE: u32 = u32::MAX;
const CHUNK: usize = 1 << 20;

struct Box_ { inputs: Vec<(File, u64)>, made: File, len: u64, most: u64, why: Option<String>, limits: StoreLimits }

impl Box_ {
    fn piece(&self, input: u32, at: u64, len: u64) -> Result<&File, Error> {
        let (file, size) = if input == MADE { (&self.made, self.len) } else {
            let (file, size) = self.inputs.get(input as usize).ok_or_else(|| Error::new("no such input"))?;
            (file, *size)
        };
        match at.checked_add(len) { Some(end) if end <= size => Ok(file), _ => Err(Error::new("it's past the end")) }
    }
    fn add(&mut self, input: u32, at: u64, len: u64) -> std::io::Result<()> {
        if input != MADE {
            // The system copies, and some disks only have to note that it's the same.
            let mut from = &self.inputs[input as usize].0;
            from.seek(SeekFrom::Start(at))?;
            std::io::copy(&mut from.take(len), &mut self.made)?;
        } else {
            let apart = self.len - at; // it repeats after this many
            let mut piece = vec![0; apart.min(len).min(CHUNK as u64) as usize];
            if apart >= len || apart > CHUNK as u64 {
                let mut done = 0;
                while done < len {
                    let n = (len - done).min(piece.len() as u64) as usize;
                    self.made.read_exact_at(&mut piece[..n], at + done)?;
                    self.made.write_all(&piece[..n])?;
                    done += n as u64;
                }
            } else {
                self.made.read_exact_at(&mut piece, at)?;
                let whole = piece.repeat((CHUNK / piece.len()).max(1));
                let mut done = 0;
                while done < len {
                    let n = (len - done).min(whole.len() as u64) as usize;
                    self.made.write_all(&whole[..n])?;
                    done += n as u64;
                }
            }
        }
        self.len += len;
        Ok(())
    }
}

fn io(e: std::io::Error) -> Error { Error::new(e.to_string()) }

fn linker(engine: &Engine) -> Result<Linker<Box_>> {
    let mut l = Linker::new(engine);
    l.func_wrap("modset", "size", |c: Caller<Box_>, input: u32| -> Result<u64, Error> {
        let b = c.data();
        if input == MADE { return Ok(b.len); }
        b.inputs.get(input as usize).map(|i| i.1).ok_or_else(|| Error::new("no such input"))
    })?;
    l.func_wrap("modset", "read", |mut c: Caller<Box_>, input: u32, at: u64, to: u32, len: u32| -> Result<(), Error> {
        let Some(Extern::Memory(memory)) = c.get_export("memory") else { return Err(Error::new("no memory")) };
        let (memory, b) = memory.data_and_store_mut(&mut c);
        let to = (to as usize).checked_add(len as usize).and_then(|end| memory.get_mut(to as usize..end));
        let to = to.ok_or_else(|| Error::new("outside its memory"))?;
        b.piece(input, at, len.into())?.read_exact_at(to, at).map_err(io)
    })?;
    l.func_wrap("modset", "write", |mut c: Caller<Box_>, from: u32, len: u32| -> Result<(), Error> {
        let Some(Extern::Memory(memory)) = c.get_export("memory") else { return Err(Error::new("no memory")) };
        let (memory, b) = memory.data_and_store_mut(&mut c);
        let from = (from as usize).checked_add(len as usize).and_then(|end| memory.get(from as usize..end));
        let from = from.ok_or_else(|| Error::new("outside its memory"))?;
        if u64::from(len) > b.most - b.len { return Err(Error::new("it makes too much")); }
        b.made.write_all(from).map_err(io)?;
        b.len += u64::from(len);
        Ok(())
    })?;
    l.func_wrap("modset", "copy", |mut c: Caller<Box_>, input: u32, at: u64, len: u64| -> Result<(), Error> {
        let b = c.data_mut();
        if len > b.most - b.len { return Err(Error::new("it makes too much")); }
        // A piece of what's made only has to start in there.
        let inside = if input == MADE { len.min(b.len.saturating_sub(at)).max(1) } else { len };
        b.piece(input, at, inside)?;
        b.add(input, at, len).map_err(io)
    })?;
    l.func_wrap("modset", "crc32", |mut c: Caller<Box_>, input: u32, at: u64, len: u64| -> Result<u32, Error> {
        // It's work, so it costs, or a tool could ask for it forever.
        let fuel = c.get_fuel()?;
        c.set_fuel(fuel.checked_sub(len / 16).ok_or_else(|| Error::new("it takes too long"))?)?;
        let file = c.data().piece(input, at, len)?;
        let (mut hash, mut buffer, mut done) = (crc32fast::Hasher::new(), vec![0; CHUNK], 0);
        while done < len {
            let n = (len - done).min(CHUNK as u64) as usize;
            file.read_exact_at(&mut buffer[..n], at + done).map_err(io)?;
            hash.update(&buffer[..n]);
            done += n as u64;
        }
        Ok(hash.finalize())
    })?;
    l.func_wrap("modset", "fail", |mut c: Caller<Box_>, at: u32, len: u32| -> Result<(), Error> {
        let Some(Extern::Memory(memory)) = c.get_export("memory") else { return Err(Error::new("no memory")) };
        let why = memory.data(&c).get(at as usize..(at as usize).saturating_add(len.min(1000) as usize)).map(|w| String::from_utf8_lossy(w).into_owned());
        c.data_mut().why = why;
        Err(Error::new("the tool stopped"))
    })?;
    Ok(l)
}

struct Tool { engine: Engine, module: Module, linker: Linker<Box_> }

fn tool(wasm: &Path) -> Result<Tool> {
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, std::fs::read(wasm)?)?;
    let linker = linker(&engine)?;
    Ok(Tool { engine, module, linker })
}

fn boxed(tool: &Tool, inputs: &[&Path], to: &Path) -> Result<(u64, usize)> {
    let open = |p: &&Path| -> Result<(File, u64)> { let f = File::open(p)?; let n = f.metadata()?.len(); Ok((f, n)) };
    let inputs = inputs.iter().map(open).collect::<Result<Vec<_>>>()?;
    let total: u64 = inputs.iter().map(|i| i.1).sum();
    let made = File::options().read(true).write(true).create(true).truncate(true).open(to)?;
    let limits = StoreLimitsBuilder::new().memory_size(64 << 20).build();
    let mut store = Store::new(&tool.engine, Box_ { inputs, made, len: 0, most: total * 4 + (1 << 30), why: None, limits });
    store.limiter(|b| &mut b.limits);
    let fuel = 500_000_000 + total;
    store.set_fuel(fuel)?;
    let it = tool.linker.instantiate_and_start(&mut store, &tool.module)?;
    let ran = it.get_typed_func::<(), ()>(&store, "run")?.call(&mut store, ());
    if let Err(e) = ran {
        match store.data_mut().why.take() { Some(why) => bail!("{why}"), None => bail!("stopped: {e}") }
    }
    let memory = it.get_memory(&store, "memory").context("no memory")?.data(&store).len();
    Ok((fuel - store.get_fuel()?, memory))
}

fn number(mut n: u64) -> Vec<u8> {
    let mut out = vec![];
    loop { let x = (n & 0x7f) as u8; n >>= 7; if n == 0 { out.push(0x80 | x); return out; } out.push(x); n -= 1; }
}
fn sealed(mut p: Vec<u8>, from: u32, to: u32) -> Vec<u8> {
    p.extend(from.to_le_bytes()); p.extend(to.to_le_bytes());
    let s = crc32fast::hash(&p); p.extend(s.to_le_bytes()); p
}
/// Keeps all but the last four bytes, for a file of any size.
fn small_patch(file: &Path) -> Result<Vec<u8>> {
    let f = File::open(file)?; let n = f.metadata()?.len();
    let (mut old, mut b, mut at) = (crc32fast::Hasher::new(), vec![0; CHUNK], 0u64);
    let mut new = crc32fast::Hasher::new();
    while at < n - 4 { let k = (n - 4 - at).min(CHUNK as u64) as usize; f.read_exact_at(&mut b[..k], at)?; old.update(&b[..k]); new.update(&b[..k]); at += k as u64; }
    f.read_exact_at(&mut b[..4], n - 4)?; old.update(&b[..4]); new.update(b"TEST");
    let mut p = b"BPS1".to_vec();
    for x in [n, n, 0, (n - 5) << 2, 3 << 2 | 1] { p.extend(number(x)); }
    p.extend(b"TEST");
    Ok(sealed(p, old.finalize(), new.finalize()))
}

struct Random(u64);
impl Random { fn below(&mut self, n: u64) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 % n.max(1) } }

/// A patch with every kind of piece, right or a bit wrong.
fn random_patch(r: &mut Random, file: &[u8]) -> Vec<u8> {
    let (mut body, mut made, mut ff, mut fm) = (vec![], Vec::<u8>::new(), 0i64, 0i64);
    let signed = |d: i64| number(d.unsigned_abs() << 1 | u64::from(d < 0));
    for _ in 0..r.below(12) {
        let len = 1 + r.below(200);
        match r.below(4) {
            0 if made.len() + len as usize <= file.len() => { let a = made.len(); made.extend(&file[a..a + len as usize]); body.extend(number((len - 1) << 2)); }
            1 => { let b: Vec<u8> = (0..len).map(|_| r.below(256) as u8).collect(); body.extend(number((len - 1) << 2 | 1)); body.extend(&b); made.extend(b); }
            2 if (len as usize) < file.len() => { let a = r.below(file.len() as u64 - len) as i64; body.extend(number((len - 1) << 2 | 2)); body.extend(signed(a - ff)); made.extend(&file[a as usize..a as usize + len as usize]); ff = a + len as i64; }
            3 if !made.is_empty() => { let a = r.below(made.len() as u64) as i64; body.extend(number((len - 1) << 2 | 3)); body.extend(signed(a - fm)); for i in 0..len as usize { made.push(made[a as usize + i]); } fm = a + len as i64; }
            _ => {}
        }
    }
    let mut p = b"BPS1".to_vec();
    p.extend(number(file.len() as u64)); p.extend(number(made.len() as u64)); p.extend(number(0)); p.extend(body);
    let mut p = sealed(p, crc32fast::hash(file), crc32fast::hash(&made));
    if r.below(3) == 0 { // damaged, but with a good checksum, so that it gets further
        let n = p.len(); let at = 4 + r.below(n as u64 - 8) as usize; p[at] ^= 1 << r.below(8);
        let s = crc32fast::hash(&p[..n - 4]); p[n - 4..].copy_from_slice(&s.to_le_bytes());
    }
    p
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let tool = tool(Path::new(&a[0])).map_err(|e| { println!("refused: {e:#}"); e })?;
    let dir = Path::new(&a[3]); let to = dir.join("made");
    if a[1] == "random" {
        let mut r = Random(0x9e3779b97f4a7c15); let (mut good, mut bad) = (0, 0);
        for i in 0..a[2].parse::<u32>()? {
            let file: Vec<u8> = (0..r.below(3000)).map(|_| r.below(256) as u8).collect();
            let patch = random_patch(&mut r, &file);
            std::fs::write(dir.join("f"), &file)?; std::fs::write(dir.join("p"), &patch)?;
            let boxed = boxed(&tool, &[&dir.join("f"), &dir.join("p")], &to).and_then(|_| Ok(std::fs::read(&to)?));
            match (bps::apply(&patch, &file), boxed) {
                (Ok(x), Ok(y)) if x == y => good += 1,
                (Err(_), Err(_)) => bad += 1,
                (x, y) => bail!("{i} differs: {:?} {:?}", x.map(|x| x.len()), y.map(|y| y.len())),
            }
        }
        println!("{good} made the same, {bad} refused by both"); return Ok(());
    }
    let file = Path::new(&a[1]);
    let patch = dir.join("patch");
    std::fs::write(&patch, if a[2] == "-" { small_patch(file)? } else { std::fs::read(&a[2])? })?;
    let t = Instant::now();
    match boxed(&tool, &[file, &patch], &to) {
        Ok((fuel, memory)) => {
            print!("tool {:?} (fuel {fuel}, its memory {} KB)", t.elapsed(), memory >> 10);
            if file.metadata()?.len() < 1 << 30 {
                let mut f = vec![]; File::open(file)?.read_to_end(&mut f)?;
                let t = Instant::now(); let native = bps::apply(&std::fs::read(&patch)?, &f)?; let took = t.elapsed();
                print!(", built in {took:?}, same: {}", native == std::fs::read(&to)?);
            }
            println!();
        }
        Err(e) => println!("tool {:?}: {e:#}", t.elapsed()),
    }
    Ok(())
}
