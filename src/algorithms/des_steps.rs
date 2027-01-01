//! What DES holds between its steps, for the pictures. It uses the tables and the round
//! function of `hand/des.rs`, and tests compare both. For teaching, not for protecting data.

use super::hand::des::{DesCipher, E, IP, P, S, feistel, permute, round_keys};

/// The bit of `value` at `place`, counting from the left of a number `width` bits wide.
pub fn bit(value: u64, width: usize, place: usize) -> bool {
    (value >> (width - 1 - place)) & 1 == 1
}

/// The left and right half after the first shuffle, and then after each of the 16 rounds.
pub fn halves(block: u64, key: u64) -> [(u64, u64); 17] {
    let block = permute(block, 64, &IP);
    let mut state = (block >> 32, block & 0xFFFF_FFFF);
    let keys = round_keys(key);
    std::array::from_fn(|round| {
        if round > 0 {
            state = (state.1, state.0 ^ feistel(state.1, keys[round - 1]));
        }
        state
    })
}

/// The states inside the round function.
pub struct Mix {
    /// 48 bits: the key has been mixed in.
    pub mixed: u64,
    /// 32 bits: what the S-boxes gave.
    pub substituted: u64,
}

pub fn mix(right: u64, round_key: u64) -> Mix {
    let mixed = permute(right, 32, &E) ^ round_key;
    let substituted = (0..8).fold(0, |output, number| {
        (output << 4) | u64::from(s_box(number, six_bits(mixed, number)).2)
    });
    Mix { mixed, substituted }
}

/// The six bits that go into an S-box. The boxes are numbered from 0 here.
pub fn six_bits(mixed: u64, number: usize) -> u8 {
    ((mixed >> (42 - 6 * number)) & 0b11_1111) as u8
}

/// The row, the column and the number found there.
pub fn s_box(number: usize, six: u8) -> (usize, usize, u8) {
    let row = usize::from(((six >> 4) & 0b10) | (six & 1));
    let column = usize::from((six >> 1) & 0b1111);
    (row, column, S[number][row * 16 + column])
}

/// Where the 32 bits from the S-boxes go: entry `n` is the new place of bit `n`.
pub fn after_p() -> [usize; 32] {
    places(&P)
}

/// Turns a table of "take this bit next" into "this bit goes there".
pub fn places<const N: usize>(table: &[u8; N]) -> [usize; N] {
    let mut places = [0; N];
    for (to, &from) in table.iter().enumerate() {
        places[usize::from(from) - 1] = to;
    }
    places
}

/// The key with number `guess` among those that share their first 40 bits with `known`.
/// Each byte gets an odd number of ones, as the standard asks.
pub fn key_from(known: u64, guess: u16) -> u64 {
    let mut bytes = known.to_be_bytes();
    bytes[5] = (bytes[5] & 0b1111_1000) | ((guess >> 14) as u8) << 1;
    bytes[6] = ((guess >> 7) as u8) << 1;
    bytes[7] = (guess as u8) << 1;
    for byte in &mut bytes[5..] {
        *byte = (*byte & 0xFE) | u8::from(byte.count_ones() % 2 == 0);
    }
    u64::from_be_bytes(bytes)
}

/// Letters, digits, spaces and common signs.
fn looks_like_text(block: u64) -> bool {
    block
        .to_be_bytes()
        .iter()
        .all(|&b| b.is_ascii_alphanumeric() || b" .,'?!-:;".contains(&b))
}

/// What a search finds out about one key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verdict {
    Wrong,
    /// The first block turned into text by chance. The second did not.
    FalseAlarm,
    Found,
}

/// Tries one key on two encrypted blocks.
pub fn try_key(blocks: [u64; 2], key: u64) -> Verdict {
    let des = DesCipher { key };
    if !looks_like_text(des.decrypt_block(blocks[0])) {
        Verdict::Wrong
    } else if !looks_like_text(des.decrypt_block(blocks[1])) {
        Verdict::FalseAlarm
    } else {
        Verdict::Found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::hand::des::FP;

    const KEY: u64 = 0x1334_5779_9BBC_DFF1;
    const BLOCK: u64 = 0x0123_4567_89AB_CDEF;

    /// L and R of the worked example by J. Orlin Grabbe, "The DES Algorithm Illustrated".
    #[test]
    fn halves_of_the_published_example() {
        let halves = halves(BLOCK, KEY);
        assert_eq!(halves[0], (0xCC00_CCFF, 0xF0AA_F0AA));
        assert_eq!(halves[1], (0xF0AA_F0AA, 0xEF4A_6544));
        assert_eq!(halves[16], (0x4342_3234, 0x0A4C_D995));
        let joined = (halves[16].1 << 32) | halves[16].0;
        let result = permute(joined, 64, &FP);
        assert_eq!(result, 0x85E8_1354_0F0A_B405);
        assert_eq!(result, DesCipher { key: KEY }.encrypt_block(BLOCK));
    }

    /// The same example, inside round 1.
    #[test]
    fn inside_the_published_round() {
        let key = round_keys(KEY)[0];
        assert_eq!(
            key,
            0b000110_110000_001011_101111_111111_000111_000001_110010
        );
        let mix = mix(0xF0AA_F0AA, key);
        assert_eq!(
            mix.mixed,
            0b011000_010001_011110_111010_100001_100110_010100_100111
        );
        assert_eq!(mix.substituted, 0x5C82_B597);
        assert_eq!(s_box(0, six_bits(mix.mixed, 0)), (0, 12, 5));
        assert_eq!(permute(mix.substituted, 32, &P), feistel(0xF0AA_F0AA, key));
    }

    /// The four weak keys listed by Wikipedia, "Weak key". The DES page mentions them.
    #[test]
    fn weak_keys_undo_themselves() {
        for key in [
            0x0101_0101_0101_0101,
            0xFEFE_FEFE_FEFE_FEFE,
            0xE0E0_E0E0_F1F1_F1F1,
            0x1F1F_1F1F_0E0E_0E0E,
        ] {
            let des = DesCipher { key };
            assert_eq!(des.encrypt_block(des.encrypt_block(BLOCK)), BLOCK);
        }
    }

    #[test]
    fn places_undo_the_table() {
        for (from, to) in places(&IP).into_iter().enumerate() {
            assert_eq!(usize::from(IP[to]), from + 1);
        }
        assert_eq!(after_p()[15], 0, "P takes bit 16 first");
    }

    #[test]
    fn guessed_keys_differ_and_keep_the_known_part() {
        let mut keys: Vec<u64> = (0..=u16::MAX).map(|guess| key_from(KEY, guess)).collect();
        for key in &keys {
            assert_eq!(key >> 24, KEY >> 24);
            assert!(key.to_be_bytes().iter().all(|b| b.count_ones() % 2 == 1));
        }
        // The last bit of each byte does not count, so leave it out.
        keys.iter_mut()
            .for_each(|key| *key &= !0x0101_0101_0101_0101);
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), 1 << 16);
    }

    #[test]
    fn a_search_tells_keys_apart() {
        let key = key_from(KEY, 40_000);
        let des = DesCipher { key };
        let blocks = [*b"Meet at ", *b"the ghat"].map(|b| des.encrypt_block(u64::from_be_bytes(b)));
        assert_eq!(try_key(blocks, key), Verdict::Found);
        assert_eq!(try_key(blocks, key ^ 2), Verdict::Wrong);
        let odd = [*b"Meet at ", [0xFF; 8]].map(|b| des.encrypt_block(u64::from_be_bytes(b)));
        assert_eq!(try_key(odd, key), Verdict::FalseAlarm);
    }
}
