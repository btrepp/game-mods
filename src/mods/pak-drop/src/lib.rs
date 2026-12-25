//! Drops files from Unreal paks, for modset. A pak has an index of its files at the end, so it only needs
//! another index.
//!
//! What a tool is: docs/modset/packages/tool.md

// It's only for modset, or for its tests.
#![cfg(any(test, target_arch = "wasm32"))]

mod drop;
mod footer;
mod index;
mod names;
mod reader;

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn edit() {
    modset_tool::run(drop::edit);
}
