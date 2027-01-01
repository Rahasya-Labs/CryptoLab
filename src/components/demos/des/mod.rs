//! The moving pictures on the DES page. All of them show one sample block and key.

pub mod avalanche;
pub mod blocks;
pub mod crack;
pub mod journey;
pub mod keys;
pub mod machine;
pub mod mixer;
pub mod round;
pub mod s_box;

/// The eight letters that the pictures encrypt.
const TEXT: &[u8; 8] = b"Namaste!";

const fn block() -> u64 {
    u64::from_be_bytes(*TEXT)
}

/// The sample key of J. Orlin Grabbe, "The DES Algorithm Illustrated".
pub const KEY: u64 = 0x1334_5779_9BBC_DFF1;

/// A number as hex, in groups of four digits.
fn hex(value: u64, digits: usize) -> String {
    let all = format!("{value:0digits$X}");
    let groups: Vec<&str> = (0..digits)
        .step_by(4)
        .map(|start| &all[start..(start + 4).min(digits)])
        .collect();
    // Spaces that never break a line.
    groups.join("\u{a0}")
}

/// Reads a picture as a number: the squares in view, row by row.
#[cfg(test)]
fn read(bits: &[crate::components::bit_field::Bit]) -> u64 {
    let mut seen: Vec<_> = bits.iter().filter(|bit| !bit.gone).collect();
    seen.sort_by(|a, b| {
        (a.row, a.column)
            .partial_cmp(&(b.row, b.column))
            .expect("places are numbers")
    });
    for pair in seen.windows(2) {
        assert!(
            (pair[0].row, pair[0].column) != (pair[1].row, pair[1].column),
            "two squares in one place"
        );
    }
    seen.iter()
        .fold(0, |value, bit| (value << 1) | u64::from(bit.on))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_comes_in_groups() {
        assert_eq!(hex(0xAB, 8), "0000\u{a0}00AB");
        assert_eq!(hex(KEY, 16), "1334\u{a0}5779\u{a0}9BBC\u{a0}DFF1");
    }
}
