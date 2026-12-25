//! The functions that modset has for tools.

use crate::files::{Files, Input};
use anyhow::Result;

#[link(wasm_import_module = "modset")]
unsafe extern "C" {
    unsafe fn input(name: *const u8, len: usize) -> i32;
    safe fn size(input: u32) -> u64;
    unsafe fn read(input: u32, at: u64, to: *mut u8, len: usize);
    safe fn copy(input: u32, at: u64, len: u64);
    unsafe fn write(from: *const u8, len: usize);
    safe fn crc32(input: u32, at: u64, len: u64) -> u32;
    unsafe fn note(from: *const u8, len: usize);
    unsafe fn fail(why: *const u8, len: usize);
}

pub struct Modset;

/// Does a job, and if it can't be done, has modset tell the player why.
pub fn run(job: impl FnOnce(&mut Modset) -> Result<()>) {
    if let Err(why) = job(&mut Modset) {
        let why = format!("{why:#}");
        // SAFETY: it only reads those bytes. modset doesn't go on with the tool after this.
        unsafe { fail(why.as_ptr(), why.len()) }
    }
}

impl Files for Modset {
    fn find(&self, name: &str) -> Option<Input> {
        // SAFETY: it only reads those bytes.
        let number = unsafe { input(name.as_ptr(), name.len()) };
        u32::try_from(number).ok().map(Input)
    }

    fn size(&self, input: Input) -> u64 {
        size(input.0)
    }

    fn read(&self, input: Input, at: u64, to: &mut [u8]) {
        // SAFETY: it only writes to those bytes.
        unsafe { read(input.0, at, to.as_mut_ptr(), to.len()) }
    }

    fn copy(&mut self, input: Input, at: u64, len: u64) {
        copy(input.0, at, len);
    }

    fn write(&mut self, bytes: &[u8]) {
        // SAFETY: it only reads those bytes.
        unsafe { write(bytes.as_ptr(), bytes.len()) }
    }

    fn crc32(&self, input: Input, at: u64, len: u64) -> u32 {
        crc32(input.0, at, len)
    }

    fn note(&mut self, text: &str) {
        // SAFETY: it only reads those bytes.
        unsafe { note(text.as_ptr(), text.len()) }
    }
}
