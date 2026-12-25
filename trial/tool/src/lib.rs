//! modset's own BPS code, as a tool: bytes in, bytes out, and nothing else.
#[path = "../../../src/apps/modset/src/bps.rs"]
mod bps;
use std::cell::RefCell;

thread_local! {
    static INPUTS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Room for the next input, which the host then fills.
#[unsafe(no_mangle)]
pub extern "C" fn input(len: usize) -> *mut u8 {
    INPUTS.with_borrow_mut(|all| {
        all.push(vec![0; len]);
        all.last_mut().map_or(std::ptr::null_mut(), |v| v.as_mut_ptr())
    })
}

/// The file, then the patch. 0 if it worked; or else the output says why not.
#[unsafe(no_mangle)]
pub extern "C" fn run() -> u32 {
    let made = INPUTS.with_borrow(|all| match all.as_slice() {
        [file, patch] => bps::apply(patch, file),
        _ => Err(anyhow::anyhow!("it takes a file and a patch")),
    });
    let (bytes, failed) = match made {
        Ok(bytes) => (bytes, 0),
        Err(e) => (format!("{e:#}").into_bytes(), 1),
    };
    OUTPUT.set(bytes);
    failed
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    OUTPUT.with_borrow(|out| out.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn output_len() -> usize {
    OUTPUT.with_borrow(Vec::len)
}
