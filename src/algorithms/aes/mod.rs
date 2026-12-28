//! Teaching model of AES. Not for protecting real data.

/// The AES state, indexed `[row][column]`.
pub type State = [[u8; 4]; 4];

/// Arranges a 16-byte block as the AES state, indexed `[row][column]`.
///
/// FIPS 197 section 3.4 fills the state column by column:
/// `state[r][c] = block[r + 4c]`.
pub fn state_from_block(block: &[u8; 16]) -> [[u8; 4]; 4] {
    std::array::from_fn(|row| std::array::from_fn(|column| block[row + 4 * column]))
}

/// ShiftRows (FIPS 197 section 5.1.2): row `r` moves `r` places to the left, wrapping round.
pub fn shift_rows(state: &[[u8; 4]; 4]) -> [[u8; 4]; 4] {
    let mut shifted = *state;
    for (row, bytes) in shifted.iter_mut().enumerate() {
        bytes.rotate_left(row);
    }
    shifted
}

/// Multiplies in the AES field, GF(2^8) (FIPS 197 section 4.2).
const fn multiply(mut a: u8, mut b: u8) -> u8 {
    let mut product = 0;
    while b != 0 {
        if b & 1 != 0 {
            product ^= a;
        }
        let overflow = a & 0x80 != 0;
        a <<= 1;
        if overflow {
            a ^= 0x1b;
        }
        b >>= 1;
    }
    product
}

/// The substitution for one byte: its inverse in the field, then a bit mix (FIPS 197 section 5.1.1).
const fn substitute(byte: u8) -> u8 {
    // The inverse of `byte` is `byte` to the power 254. Zero stays zero.
    let mut inverse = 1;
    let mut count = 0;
    while count < 254 {
        inverse = multiply(inverse, byte);
        count += 1;
    }
    inverse
        ^ inverse.rotate_left(1)
        ^ inverse.rotate_left(2)
        ^ inverse.rotate_left(3)
        ^ inverse.rotate_left(4)
        ^ 0x63
}

static S_BOX: [u8; 256] = {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        table[byte] = substitute(byte as u8);
        byte += 1;
    }
    table
};

fn sub_bytes(state: &State) -> State {
    state.map(|row| row.map(|byte| S_BOX[usize::from(byte)]))
}

/// MixColumns (FIPS 197 section 5.1.3): every new byte depends on its whole column.
fn mix_columns(state: &State) -> State {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            let byte = |down: usize| state[(row + down) % 4][column];
            multiply(byte(0), 2) ^ multiply(byte(1), 3) ^ byte(2) ^ byte(3)
        })
    })
}

fn add_round_key(state: &State, key: &State) -> State {
    std::array::from_fn(|row| std::array::from_fn(|column| state[row][column] ^ key[row][column]))
}

/// The key for the round after `key`'s (FIPS 197 section 5.2).
fn next_round_key(key: &State, constant: u8) -> State {
    let mut next = *key;
    for row in 0..4 {
        next[row][0] ^= S_BOX[usize::from(key[(row + 1) % 4][3])];
    }
    next[0][0] ^= constant;
    for column in 1..4 {
        for row in &mut next {
            row[column] ^= row[column - 1];
        }
    }
    next
}

/// Encrypts one block with AES-128 and keeps every state on the way: the message,
/// the state after the first key is added, then the state after each of the ten rounds.
pub fn encryption_states(block: &[u8; 16], key: &[u8; 16]) -> [State; 12] {
    let mut states = [state_from_block(block); 12];
    let mut round_key = state_from_block(key);
    let mut constant = 1;
    states[1] = add_round_key(&states[0], &round_key);
    for round in 1..=10 {
        round_key = next_round_key(&round_key, constant);
        constant = multiply(constant, 2);
        let mut state = shift_rows(&sub_bytes(&states[round]));
        if round < 10 {
            state = mix_columns(&state);
        }
        states[round + 1] = add_round_key(&state, &round_key);
    }
    states
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Input block and starting state from FIPS 197, Appendix B.
    #[test]
    fn block_fills_state_column_by_column() {
        let block = [
            0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37,
            0x07, 0x34,
        ];
        assert_eq!(
            state_from_block(&block),
            [
                [0x32, 0x88, 0x31, 0xe0],
                [0x43, 0x5a, 0x31, 0x37],
                [0xf6, 0x30, 0x98, 0x07],
                [0xa8, 0x8d, 0xa2, 0x34],
            ]
        );
    }

    /// Round 1 of FIPS 197, Appendix B: the state after SubBytes, then after ShiftRows.
    #[test]
    fn shift_rows_matches_the_standard() {
        let before = [
            [0xd4, 0xe0, 0xb8, 0x1e],
            [0x27, 0xbf, 0xb4, 0x41],
            [0x11, 0x98, 0x5d, 0x52],
            [0xae, 0xf1, 0xe5, 0x30],
        ];
        let after = [
            [0xd4, 0xe0, 0xb8, 0x1e],
            [0xbf, 0xb4, 0x41, 0x27],
            [0x5d, 0x52, 0x11, 0x98],
            [0x30, 0xae, 0xf1, 0xe5],
        ];
        assert_eq!(shift_rows(&before), after);
    }

    /// FIPS 197, Appendix B and Appendix C.1.
    #[test]
    fn encryption_matches_the_standard() {
        let vectors: [[u128; 3]; 2] = [
            [
                0x3243f6a8885a308d313198a2e0370734,
                0x2b7e151628aed2a6abf7158809cf4f3c,
                0x3925841d02dc09fbdc118597196a0b32,
            ],
            [
                0x00112233445566778899aabbccddeeff,
                0x000102030405060708090a0b0c0d0e0f,
                0x69c4e0d86a7b0430d8cdb78070b4c55a,
            ],
        ];
        for [block, key, ciphertext] in vectors {
            let states = encryption_states(&block.to_be_bytes(), &key.to_be_bytes());
            assert_eq!(states[11], state_from_block(&ciphertext.to_be_bytes()));
        }
    }
}
