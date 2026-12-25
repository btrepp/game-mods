//! Sets values in JSON files, for modset.
//!
//! What a tool is: docs/modset/packages/tool.md

// It's only for modset, or for its tests.
#![cfg(any(test, target_arch = "wasm32"))]

mod format;
mod json;

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn edit() {
    modset_tool::run(modset_tool::values::edit::<format::Json>);
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn undo() {
    modset_tool::run(modset_tool::values::undo::<format::Json>);
}
