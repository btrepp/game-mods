//! What modset does for a tool.

use anyhow::{Context, Result};

#[derive(Clone, Copy, Debug)]
pub enum Input {
    /// The one to change.
    File,
    /// What to do to it. For undoing, the note about that.
    Request,
    /// What's been made so far.
    Made,
}

/// modset stops the tool if it asks for something that isn't there.
pub trait Files {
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

/// All of it, which has to fit in the tool's memory.
pub fn text(files: &impl Files, input: Input) -> Result<String> {
    let mut bytes = vec![0; usize::try_from(files.size(input))?];
    files.read(input, 0, &mut bytes);
    String::from_utf8(bytes).context("it isn't UTF-8 text")
}
