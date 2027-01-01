//! DES (Data Encryption Standard) is a block cipher: 64 bits in, 64 bits out, with a 56 bit key.
//! Standard: <https://csrc.nist.gov/pubs/fips/46-3/final>
//!
//! **DES is broken and the standard is withdrawn.** Its key is short enough to try every one.
//! This code is for learning only. Use AES to protect real data.
//!
//! # How one block is encrypted
//! ```text
//! block  -> initial permutation -> left half L, right half R
//! 16 times: L, R = R, L xor f(R, round key)
//! R then L -> final permutation
//! f: expand R to 48 bits, xor with the round key, 8 S-boxes, permutation P
//! ```
//! Decryption is the same, with the round keys in reverse order.
//!
//! # How a message is handled here
//! The text is split into blocks of 8 bytes, each encrypted on its own (ECB mode), so equal
//! blocks give equal output. PKCS#7 padding fills the last block. The result is shown in hex.
//!
//! In every table, bit 1 is the leftmost bit, as in the standard.

// The blocks are as long as the algorithm says, which reads more clearly as a chunk size.
#![allow(clippy::chunks_exact_to_as_chunks)]

use super::base::Cipher;

// Initial permutation
#[rustfmt::skip]
pub(crate) const IP: [u8; 64] = [
    58, 50, 42, 34, 26, 18, 10, 2, 60, 52, 44, 36, 28, 20, 12, 4,
    62, 54, 46, 38, 30, 22, 14, 6, 64, 56, 48, 40, 32, 24, 16, 8,
    57, 49, 41, 33, 25, 17,  9, 1, 59, 51, 43, 35, 27, 19, 11, 3,
    61, 53, 45, 37, 29, 21, 13, 5, 63, 55, 47, 39, 31, 23, 15, 7,
];

// Final permutation, the reverse of IP
#[rustfmt::skip]
pub(crate) const FP: [u8; 64] = [
    40, 8, 48, 16, 56, 24, 64, 32, 39, 7, 47, 15, 55, 23, 63, 31,
    38, 6, 46, 14, 54, 22, 62, 30, 37, 5, 45, 13, 53, 21, 61, 29,
    36, 4, 44, 12, 52, 20, 60, 28, 35, 3, 43, 11, 51, 19, 59, 27,
    34, 2, 42, 10, 50, 18, 58, 26, 33, 1, 41,  9, 49, 17, 57, 25,
];

// Expansion of a half block from 32 to 48 bits
#[rustfmt::skip]
pub(crate) const E: [u8; 48] = [
    32,  1,  2,  3,  4,  5,  4,  5,  6,  7,  8,  9,
     8,  9, 10, 11, 12, 13, 12, 13, 14, 15, 16, 17,
    16, 17, 18, 19, 20, 21, 20, 21, 22, 23, 24, 25,
    24, 25, 26, 27, 28, 29, 28, 29, 30, 31, 32,  1,
];

// Permutation applied after the S-boxes
#[rustfmt::skip]
pub(crate) const P: [u8; 32] = [
    16,  7, 20, 21, 29, 12, 28, 17,  1, 15, 23, 26,  5, 18, 31, 10,
     2,  8, 24, 14, 32, 27,  3,  9, 19, 13, 30,  6, 22, 11,  4, 25,
];

// Key schedule: picks 56 of the 64 key bits, leaving out the parity bits
#[rustfmt::skip]
pub(crate) const PC1: [u8; 56] = [
    57, 49, 41, 33, 25, 17,  9,  1, 58, 50, 42, 34, 26, 18,
    10,  2, 59, 51, 43, 35, 27, 19, 11,  3, 60, 52, 44, 36,
    63, 55, 47, 39, 31, 23, 15,  7, 62, 54, 46, 38, 30, 22,
    14,  6, 61, 53, 45, 37, 29, 21, 13,  5, 28, 20, 12,  4,
];

// Key schedule: picks 48 of the 56 bits for one round key
#[rustfmt::skip]
pub(crate) const PC2: [u8; 48] = [
    14, 17, 11, 24,  1,  5,  3, 28, 15,  6, 21, 10,
    23, 19, 12,  4, 26,  8, 16,  7, 27, 20, 13,  2,
    41, 52, 31, 37, 47, 55, 30, 40, 51, 45, 33, 48,
    44, 49, 39, 56, 34, 53, 46, 42, 50, 36, 29, 32,
];

// How far the key halves rotate in each round
pub(crate) const ROTATIONS: [u32; 16] = [1, 1, 2, 2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1];

// Each S-box has 4 rows of 16 numbers
#[rustfmt::skip]
pub(crate) const S: [[u8; 64]; 8] = [
    [
        14,  4, 13,  1,  2, 15, 11,  8,  3, 10,  6, 12,  5,  9,  0,  7,
         0, 15,  7,  4, 14,  2, 13,  1, 10,  6, 12, 11,  9,  5,  3,  8,
         4,  1, 14,  8, 13,  6,  2, 11, 15, 12,  9,  7,  3, 10,  5,  0,
        15, 12,  8,  2,  4,  9,  1,  7,  5, 11,  3, 14, 10,  0,  6, 13,
    ],
    [
        15,  1,  8, 14,  6, 11,  3,  4,  9,  7,  2, 13, 12,  0,  5, 10,
         3, 13,  4,  7, 15,  2,  8, 14, 12,  0,  1, 10,  6,  9, 11,  5,
         0, 14,  7, 11, 10,  4, 13,  1,  5,  8, 12,  6,  9,  3,  2, 15,
        13,  8, 10,  1,  3, 15,  4,  2, 11,  6,  7, 12,  0,  5, 14,  9,
    ],
    [
        10,  0,  9, 14,  6,  3, 15,  5,  1, 13, 12,  7, 11,  4,  2,  8,
        13,  7,  0,  9,  3,  4,  6, 10,  2,  8,  5, 14, 12, 11, 15,  1,
        13,  6,  4,  9,  8, 15,  3,  0, 11,  1,  2, 12,  5, 10, 14,  7,
         1, 10, 13,  0,  6,  9,  8,  7,  4, 15, 14,  3, 11,  5,  2, 12,
    ],
    [
         7, 13, 14,  3,  0,  6,  9, 10,  1,  2,  8,  5, 11, 12,  4, 15,
        13,  8, 11,  5,  6, 15,  0,  3,  4,  7,  2, 12,  1, 10, 14,  9,
        10,  6,  9,  0, 12, 11,  7, 13, 15,  1,  3, 14,  5,  2,  8,  4,
         3, 15,  0,  6, 10,  1, 13,  8,  9,  4,  5, 11, 12,  7,  2, 14,
    ],
    [
         2, 12,  4,  1,  7, 10, 11,  6,  8,  5,  3, 15, 13,  0, 14,  9,
        14, 11,  2, 12,  4,  7, 13,  1,  5,  0, 15, 10,  3,  9,  8,  6,
         4,  2,  1, 11, 10, 13,  7,  8, 15,  9, 12,  5,  6,  3,  0, 14,
        11,  8, 12,  7,  1, 14,  2, 13,  6, 15,  0,  9, 10,  4,  5,  3,
    ],
    [
        12,  1, 10, 15,  9,  2,  6,  8,  0, 13,  3,  4, 14,  7,  5, 11,
        10, 15,  4,  2,  7, 12,  9,  5,  6,  1, 13, 14,  0, 11,  3,  8,
         9, 14, 15,  5,  2,  8, 12,  3,  7,  0,  4, 10,  1, 13, 11,  6,
         4,  3,  2, 12,  9,  5, 15, 10, 11, 14,  1,  7,  6,  0,  8, 13,
    ],
    [
         4, 11,  2, 14, 15,  0,  8, 13,  3, 12,  9,  7,  5, 10,  6,  1,
        13,  0, 11,  7,  4,  9,  1, 10, 14,  3,  5, 12,  2, 15,  8,  6,
         1,  4, 11, 13, 12,  3,  7, 14, 10, 15,  6,  8,  0,  5,  9,  2,
         6, 11, 13,  8,  1,  4, 10,  7,  9,  5,  0, 15, 14,  2,  3, 12,
    ],
    [
        13,  2,  8,  4,  6, 15, 11,  1, 10,  9,  3, 14,  5,  0, 12,  7,
         1, 15, 13,  8, 10,  3,  7,  4, 12,  5,  6, 11,  0, 14,  9,  2,
         7, 11,  4,  1,  9, 12, 14,  2,  0,  6, 10, 13, 15,  3,  5,  8,
         2,  1, 14,  7,  4, 10,  8, 13, 15, 12,  9,  0,  3,  5,  6, 11,
    ],
];

// Builds a new number by taking the listed bits of `input`, which is `width` bits wide
pub(crate) fn permute(input: u64, width: u32, table: &[u8]) -> u64 {
    table.iter().fold(0, |output, &bit| {
        (output << 1) | ((input >> (width - bit as u32)) & 1)
    })
}

// The 16 round keys of 48 bits each
pub(crate) fn round_keys(key: u64) -> [u64; 16] {
    const HALF: u64 = (1 << 28) - 1;
    let key = permute(key, 64, &PC1);
    let (mut c, mut d) = (key >> 28, key & HALF);

    ROTATIONS.map(|n| {
        c = ((c << n) | (c >> (28 - n))) & HALF;
        d = ((d << n) | (d >> (28 - n))) & HALF;
        permute((c << 28) | d, 56, &PC2)
    })
}

// The round function f
pub(crate) fn feistel(right: u64, round_key: u64) -> u64 {
    let mixed = permute(right, 32, &E) ^ round_key;
    let substituted = S.iter().enumerate().fold(0, |output, (i, s_box)| {
        let six = ((mixed >> (42 - 6 * i)) & 0b111111) as usize;
        // The outer two bits choose the row, the inner four the column
        let row = ((six >> 4) & 0b10) | (six & 1);
        let column = (six >> 1) & 0b1111;
        (output << 4) | s_box[row * 16 + column] as u64
    });
    permute(substituted, 32, &P)
}

fn crypt_block(block: u64, keys: impl IntoIterator<Item = u64>) -> u64 {
    let block = permute(block, 64, &IP);
    let (mut left, mut right) = (block >> 32, block & 0xFFFF_FFFF);

    for key in keys {
        (left, right) = (right, left ^ feistel(right, key));
    }

    // The halves are swapped before the final permutation
    permute((right << 32) | left, 64, &FP)
}

pub struct DesCipher {
    pub key: u64,
}

impl DesCipher {
    pub fn encrypt_block(&self, block: u64) -> u64 {
        crypt_block(block, round_keys(self.key))
    }

    pub fn decrypt_block(&self, block: u64) -> u64 {
        crypt_block(block, round_keys(self.key).into_iter().rev())
    }
}

impl Cipher for DesCipher {
    fn encrypt(&self, message: &str) -> String {
        let mut bytes = message.as_bytes().to_vec();
        // PKCS#7: add 1 to 8 bytes, each holding the number of bytes added
        let padding = 8 - bytes.len() % 8;
        bytes.resize(bytes.len() + padding, padding as u8);

        bytes
            .chunks_exact(8)
            .map(|chunk| {
                let block = u64::from_be_bytes(chunk.try_into().unwrap());
                format!("{:016X}", self.encrypt_block(block))
            })
            .collect()
    }

    // Takes the hex that encrypt returns
    fn decrypt(&self, message: &str) -> String {
        assert!(
            !message.is_empty()
                && message.len().is_multiple_of(16)
                && message.bytes().all(|b| b.is_ascii_hexdigit()),
            "encrypted message must be blocks of 16 hex digits"
        );
        let mut bytes: Vec<u8> = message
            .as_bytes()
            .chunks_exact(16)
            .flat_map(|chunk| {
                let hex = std::str::from_utf8(chunk).unwrap();
                let block = u64::from_str_radix(hex, 16).unwrap();
                self.decrypt_block(block).to_be_bytes()
            })
            .collect();

        let padding = *bytes.last().unwrap() as usize;
        assert!(
            (1..=8).contains(&padding)
                && bytes[bytes.len() - padding..]
                    .iter()
                    .all(|&b| b as usize == padding),
            "wrong key or damaged message"
        );
        bytes.truncate(bytes.len() - padding);
        String::from_utf8(bytes).expect("wrong key or damaged message")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: u64 = 0x1334_5779_9BBC_DFF1;

    // The worked example by J. Orlin Grabbe, "The DES Algorithm Illustrated"
    #[test]
    fn known_block() {
        let des = DesCipher { key: KEY };
        assert_eq!(
            des.encrypt_block(0x0123_4567_89AB_CDEF),
            0x85E8_1354_0F0A_B405
        );
        assert_eq!(
            des.decrypt_block(0x85E8_1354_0F0A_B405),
            0x0123_4567_89AB_CDEF
        );
    }

    #[test]
    fn messages_of_any_length_come_back() {
        let des = DesCipher { key: KEY };
        for message in ["", "a", "Namaste!", "Namastey!!!", "नमस्ते 🙂"] {
            let encrypted = des.encrypt(message);
            assert_eq!(encrypted.len(), (message.len() / 8 + 1) * 16);
            assert_eq!(des.decrypt(&encrypted), message);
        }
    }

    #[test]
    #[should_panic(expected = "blocks of 16 hex digits")]
    fn rejects_text_that_is_not_hex() {
        DesCipher { key: KEY }.decrypt("hello");
    }
}
