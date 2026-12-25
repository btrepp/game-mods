//! What modset does for a tool.

use anyhow::{Context, Result};

/// Something to read from, found by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input(pub(crate) u32);

/// modset stops the tool if it asks for something that isn't there.
pub trait Files {
    /// `None` if there's nothing by that name.
    fn find(&self, name: &str) -> Option<Input>;
    fn size(&self, input: Input) -> u64;
    fn read(&self, input: Input, at: u64, to: &mut [u8]);
    /// Adds a piece to the result. One of what's been made can run into itself, which repeats it.
    fn copy(&mut self, input: Input, at: u64, len: u64);
    /// Adds something of the tool's own to the result.
    fn write(&mut self, bytes: &[u8]);
    fn crc32(&self, input: Input, at: u64, len: u64) -> u32;
    /// Adds to what modset keeps for undoing this.
    fn note(&mut self, text: &str);
}

/// One that it can't do without.
pub fn input(files: &impl Files, name: &str) -> Result<Input> {
    files.find(name).with_context(|| format!("it needs {name}"))
}

/// All of it, which has to fit in the tool's memory.
pub fn text(files: &impl Files, name: &str) -> Result<String> {
    let input = input(files, name)?;
    let mut bytes = vec![0; usize::try_from(files.size(input))?];
    files.read(input, 0, &mut bytes);
    String::from_utf8(bytes).with_context(|| format!("{name} isn't UTF-8 text"))
}
