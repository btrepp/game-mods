//! What a program file is built for, from how it starts.

use crate::platform::Platform;

/// As much of a file as `platform` needs.
pub const HEAD: u64 = 4096;

pub fn platform(head: &[u8]) -> Option<Platform> {
    if head.starts_with(b"MZ") {
        windows(head)
    } else if head.starts_with(b"\x7fELF") {
        linux(head)
    } else {
        mac(head)
    }
}

fn windows(head: &[u8]) -> Option<Platform> {
    let header = usize::try_from(u32::from_le_bytes(bytes(head, 0x3c)?)).ok()?;
    if &bytes::<4>(head, header)? != b"PE\0\0" {
        return None;
    }
    match u16::from_le_bytes(bytes(head, header.checked_add(4)?)?) {
        0x8664 => Some(Platform::WindowsX64),
        0x014c => Some(Platform::WindowsX86),
        0xaa64 => Some(Platform::WindowsArm64),
        _ => None,
    }
}

fn linux(head: &[u8]) -> Option<Platform> {
    match u16::from_le_bytes(bytes(head, 18)?) {
        0x3e => Some(Platform::LinuxX64),
        0x03 => Some(Platform::LinuxX86),
        0xb7 => Some(Platform::LinuxArm64),
        _ => None,
    }
}

const MAC_X64: u32 = 0x0100_0007;
const MAC_ARM64: u32 = 0x0100_000c;

fn mac(head: &[u8]) -> Option<Platform> {
    let cpus = match &bytes::<4>(head, 0)? {
        b"\xcf\xfa\xed\xfe" => vec![u32::from_le_bytes(bytes(head, 4)?)],
        // One for each kind of Mac. Java's files start the same, but then have a big "count".
        b"\xca\xfe\xba\xbe" => (0..u32::from_be_bytes(bytes(head, 4)?).min(8))
            .filter_map(|i| {
                let at = usize::try_from(i).ok()?.checked_mul(20)?.checked_add(8)?;
                Some(u32::from_be_bytes(bytes(head, at)?))
            })
            .collect(),
        _ => return None,
    };
    if cpus.contains(&MAC_ARM64) {
        Some(Platform::MacArm64)
    } else {
        cpus.contains(&MAC_X64).then_some(Platform::MacX64)
    }
}

fn bytes<const N: usize>(head: &[u8], at: usize) -> Option<[u8; N]> {
    head.get(at..at.checked_add(N)?)?.try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_builds_apart() {
        let pe = |machine: [u8; 2]| {
            let mut head = b"MZ".to_vec();
            head.resize(0x3c, 0);
            head.extend([0x80, 0, 0, 0]);
            head.resize(0x80, 0);
            head.extend(*b"PE\0\0");
            head.extend(machine);
            platform(&head)
        };
        assert_eq!(pe([0x64, 0x86]), Some(Platform::WindowsX64));
        assert_eq!(pe([0x4c, 0x01]), Some(Platform::WindowsX86));
        let mut elf = b"\x7fELF".to_vec();
        elf.resize(18, 0);
        elf.extend([0x3e, 0]);
        assert_eq!(platform(&elf), Some(Platform::LinuxX64));
        let thin = b"\xcf\xfa\xed\xfe\x07\0\0\x01";
        assert_eq!(platform(thin), Some(Platform::MacX64));
        let mut both = b"\xca\xfe\xba\xbe\0\0\0\x02\x01\0\0\x07".to_vec();
        both.resize(28, 0);
        both.extend([1, 0, 0, 0x0c]);
        assert_eq!(platform(&both), Some(Platform::MacArm64));
        for other in [b"".as_slice(), b"MZ", b"#!/bin/sh", b"\x7fELF"] {
            assert_eq!(platform(other), None);
        }
    }
}
