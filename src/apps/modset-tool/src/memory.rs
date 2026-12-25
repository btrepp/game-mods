//! A stand-in for modset, for tests.

use crate::files::{Files, Input};

#[derive(Default)]
pub struct Memory {
    file: Vec<u8>,
    request: Vec<u8>,
    pub made: Vec<u8>,
    pub note: String,
}

pub fn memory(file: &[u8], request: &[u8]) -> Memory {
    Memory {
        file: file.to_vec(),
        request: request.to_vec(),
        ..Memory::default()
    }
}

fn piece(files: &Memory, input: Input, at: u64, len: u64) -> impl Iterator<Item = u8> {
    let from = match input {
        Input::File => &files.file,
        Input::Request => &files.request,
        Input::Made => &files.made,
    };
    let skip = usize::try_from(at).unwrap_or(usize::MAX);
    let take = usize::try_from(len).unwrap_or(usize::MAX);
    from.iter().copied().skip(skip).take(take)
}

impl Files for Memory {
    fn size(&self, input: Input) -> u64 {
        u64::try_from(piece(self, input, 0, u64::MAX).count()).unwrap_or(u64::MAX)
    }

    fn read(&self, input: Input, at: u64, to: &mut [u8]) {
        for (to, from) in to.iter_mut().zip(piece(self, input, at, u64::MAX)) {
            *to = from;
        }
    }

    fn copy(&mut self, input: Input, at: u64, len: u64) {
        for (at, _) in (at..).zip(0..len) {
            let byte: Vec<u8> = piece(self, input, at, 1).collect();
            self.made.extend(byte);
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        self.made.extend(bytes);
    }

    fn crc32(&self, input: Input, at: u64, len: u64) -> u32 {
        let bit = |sum: u32, _| (sum >> 1) ^ if sum & 1 == 1 { 0xedb8_8320 } else { 0 };
        !piece(self, input, at, len).fold(!0, |sum, byte| (0..8).fold(sum ^ u32::from(byte), bit))
    }

    fn note(&mut self, text: &str) {
        self.note.push_str(text);
    }
}
