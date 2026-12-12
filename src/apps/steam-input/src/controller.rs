//! Which connected controller Steam means (its controller index; 0 = the first).

/// Any u32 is a valid index; Steam answers for ones that don't exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControllerIndex(u32);

impl ControllerIndex {
    pub fn new(i: u32) -> Self {
        Self(i)
    }

    pub fn get(self) -> u32 {
        self.0
    }
}

impl std::str::FromStr for ControllerIndex {
    type Err = std::num::ParseIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(ControllerIndex::new)
    }
}
