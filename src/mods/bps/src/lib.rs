//! Applies BPS patches, which people make to change any kind of file without sharing the original.
//!
//! What a tool is: docs/modset/packages/tool.md

// It's only for modset, or for its tests.
#![cfg(any(test, target_arch = "wasm32"))]

mod files;
#[cfg(target_arch = "wasm32")]
mod modset;
mod number;
mod patch;

/// What modset runs.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn edit() {
    if let Err(why) = patch::apply(&mut modset::Modset) {
        modset::stop(why);
    }
}
