//! A stand-in for modset, for tests.

use crate::files::{Files, Input};

#[derive(Default)]
pub struct Memory {
    /// With their names.
    inputs: Vec<(String, Vec<u8>)>,
    pub made: Vec<u8>,
    pub note: String,
}

/// What's been made so far. The others are numbered from 0.
const MADE: Input = Input(u32::MAX);

pub fn memory(inputs: &[(&str, &[u8])]) -> Memory {
    let input = |(name, bytes): &(&str, &[u8])| ((*name).to_owned(), bytes.to_vec());
    Memory {
        inputs: inputs.iter().map(input).collect(),
        ..Memory::default()
    }
}

fn piece(files: &Memory, input: Input, at: u64, len: u64) -> impl Iterator<Item = u8> {
    let from = if input == MADE {
        Some(&files.made)
    } else {
        let number = usize::try_from(input.0).ok();
        let input = number.and_then(|number| files.inputs.get(number));
        input.map(|(_, bytes)| bytes)
    };
    let skip = usize::try_from(at).unwrap_or(usize::MAX);
    let take = usize::try_from(len).unwrap_or(usize::MAX);
    from.into_iter().flatten().copied().skip(skip).take(take)
}

impl Files for Memory {
    fn find(&self, name: &str) -> Option<Input> {
        if name == "made" {
            return Some(MADE);
        }
        let at = self.inputs.iter().position(|(input, _)| input == name)?;
        u32::try_from(at).ok().map(Input)
    }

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
