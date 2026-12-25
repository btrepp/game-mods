//! What modset does for the tool.

#[derive(Clone, Copy, Debug)]
pub enum Input {
    /// The one to change.
    File,
    Patch,
    /// What's been made so far.
    Made,
}

/// modset stops the tool if it asks for something that isn't there.
pub trait Files {
    fn size(&self, input: Input) -> u64;
    fn read(&self, input: Input, at: u64, to: &mut [u8]);
    /// Adds a piece to the result. One of what's been made can run into itself, which repeats it.
    fn copy(&mut self, input: Input, at: u64, len: u64);
    fn crc32(&self, input: Input, at: u64, len: u64) -> u32;
}
