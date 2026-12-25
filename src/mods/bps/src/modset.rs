//! The functions that modset has for tools.

use crate::files::{Files, Input};

#[link(wasm_import_module = "modset")]
unsafe extern "C" {
    safe fn size(input: u32) -> u64;
    unsafe fn read(input: u32, at: u64, to: *mut u8, len: usize);
    safe fn copy(input: u32, at: u64, len: u64);
    safe fn crc32(input: u32, at: u64, len: u64) -> u32;
    unsafe fn fail(why: *const u8, len: usize);
}

pub struct Modset;

fn number(input: Input) -> u32 {
    match input {
        Input::File => 0,
        Input::Patch => 1,
        Input::Made => u32::MAX,
    }
}

impl Files for Modset {
    fn size(&self, input: Input) -> u64 {
        size(number(input))
    }

    fn read(&self, input: Input, at: u64, to: &mut [u8]) {
        // SAFETY: it only writes to those bytes.
        unsafe { read(number(input), at, to.as_mut_ptr(), to.len()) }
    }

    fn copy(&mut self, input: Input, at: u64, len: u64) {
        copy(number(input), at, len);
    }

    fn crc32(&self, input: Input, at: u64, len: u64) -> u32 {
        crc32(number(input), at, len)
    }
}

/// modset doesn't go on with the tool after this.
pub fn stop(why: &str) {
    // SAFETY: it only reads those bytes.
    unsafe { fail(why.as_ptr(), why.len()) }
}
