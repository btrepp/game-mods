//! BPS patches as a tool. It never has a whole file: it says what the result is made of, and modset copies.
//! Inputs: 0 is the file, 1 is the patch.

mod host {
    #[link(wasm_import_module = "modset")]
    unsafe extern "C" {
        fn size(input: u32) -> u64;
        fn read(input: u32, at: u64, to: *mut u8, len: u32);
        fn copy(input: u32, at: u64, len: u64);
        fn crc32(input: u32, at: u64, len: u64) -> u32;
        fn fail(why: *const u8, len: u32) -> !;
    }
    /// What's been made so far, which can be read like an input.
    pub const MADE: u32 = u32::MAX;
    pub fn size_of(input: u32) -> u64 { unsafe { size(input) } }
    pub fn read_at(input: u32, at: u64, to: &mut [u8]) { unsafe { read(input, at, to.as_mut_ptr(), to.len() as u32) } }
    /// Adds a piece to the result. One of MADE can run into itself, which repeats it.
    pub fn add(input: u32, at: u64, len: u64) { unsafe { copy(input, at, len) } }
    pub fn crc(input: u32, at: u64, len: u64) -> u32 { unsafe { crc32(input, at, len) } }
    pub fn stop(why: &str) -> ! { unsafe { fail(why.as_ptr(), why.len() as u32) } }
}
use host::{MADE, add, crc, read_at, size_of, stop};

const FILE: u32 = 0;
const PATCH: u32 = 1;

struct Patch { at: u64, end: u64, from: u64, buffer: [u8; 4096] }

impl Patch {
    fn byte(&mut self) -> u8 {
        if self.at >= self.end { stop("the patch is cut short") }
        let into = self.at.wrapping_sub(self.from);
        if into >= 4096 || self.from == u64::MAX {
            self.from = self.at;
            let len = (self.end - self.at).min(4096) as usize;
            read_at(PATCH, self.at, &mut self.buffer[..len]);
        }
        let byte = self.buffer[(self.at - self.from) as usize];
        self.at += 1;
        byte
    }
    fn number(&mut self) -> u64 {
        let (mut all, mut unit) = (0u64, 1u64);
        loop {
            let byte = self.byte();
            let more = u64::from(byte & 0x7f).checked_mul(unit).and_then(|x| all.checked_add(x));
            all = more.unwrap_or_else(|| stop("a number is too big"));
            if byte & 0x80 != 0 { return all; }
            unit = unit.checked_mul(128).unwrap_or_else(|| stop("a number is too big"));
            all = all.checked_add(unit).unwrap_or_else(|| stop("a number is too big"));
        }
    }
    fn moved(&mut self, at: u64) -> u64 {
        let by = self.number();
        let to = if by & 1 == 1 { at.checked_sub(by >> 1) } else { at.checked_add(by >> 1) };
        to.unwrap_or_else(|| stop("it's past the end"))
    }
}

fn word(at: u64) -> u32 { let mut b = [0; 4]; read_at(PATCH, at, &mut b); u32::from_le_bytes(b) }

#[unsafe(no_mangle)]
pub extern "C" fn run() {
    let all = size_of(PATCH);
    if all < 16 { stop("it's cut short") }
    if word(0) != u32::from_le_bytes(*b"BPS1") { stop("it isn't a BPS patch") }
    let end = all - 12;
    if word(end + 8) != crc(PATCH, 0, all - 4) { stop("the patch is damaged") }
    let mut patch = Patch { at: 4, end, from: u64::MAX, buffer: [0; 4096] };
    let from_size = patch.number();
    if from_size != size_of(FILE) || word(end) != crc(FILE, 0, from_size) { stop("it's for another version of that file") }
    let size = patch.number();
    let about = patch.number();
    if about > end - patch.at { stop("it's cut short") }
    patch.at += about;
    patch.from = u64::MAX;
    let (mut made, mut from_file, mut from_made) = (0u64, 0u64, 0u64);
    while patch.at < end {
        let action = patch.number();
        let len = (action >> 2) + 1;
        if len > size - made { stop("it makes more than it says") }
        match action & 3 {
            0 => add(FILE, made, len),
            1 => {
                if len > end - patch.at { stop("it's cut short") }
                add(PATCH, patch.at, len);
                patch.at += len;
            }
            2 => { from_file = patch.moved(from_file); add(FILE, from_file, len); from_file += len; }
            _ => { from_made = patch.moved(from_made); add(MADE, from_made, len); from_made += len; }
        }
        made += len;
    }
    if made != size || word(end + 4) != crc(MADE, 0, size) { stop("the result isn't what it should be") }
}
