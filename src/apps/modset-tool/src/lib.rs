//! For making tools for modset in Rust. It has what modset does for a tool, and a stand-in for it in
//! tests. With the `values` feature, it also does most of the work for a format of settings files.
//!
//! What a tool is: docs/modset/packages/tool.md

mod files;
mod memory;
#[cfg(target_arch = "wasm32")]
mod modset;
#[cfg(feature = "values")]
pub mod values;

pub use files::{Files, Input, input, text};
pub use memory::{Memory, memory};
#[cfg(target_arch = "wasm32")]
pub use modset::run;
