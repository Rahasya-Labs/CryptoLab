//! The Polybius square: a letter becomes its row and column. An encoding, not a cipher,
//! because the square is not secret.

use super::transposition::letters;

/// The row and column, from 1, of a place in the alphabet, from 0.
pub fn pair(index: usize) -> (u8, u8) {
    (index as u8 / 5 + 1, index as u8 % 5 + 1)
}

/// Rows and columns for the letters A to Z. I and J share a square.
pub fn encode(text: &str) -> Vec<(u8, u8)> {
    letters(text)
        .into_iter()
        .map(|letter| {
            let place = letter as usize - 'A' as usize;
            pair(if letter > 'I' { place - 1 } else { place })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Polybius, Histories 10.46: kappa is letter 10 of the Greek alphabet and rho is letter 17.
    #[test]
    fn the_example_polybius_gives() {
        assert_eq!(pair(9), (2, 5));
        assert_eq!(pair(16), (4, 2));
    }

    #[test]
    fn a_word_in_english_letters() {
        let expected = [(3, 3), (1, 1), (3, 2), (1, 1), (4, 3), (4, 4), (1, 5)];
        assert_eq!(encode("Namaste!"), expected);
        assert_eq!(encode("ij z न"), [(2, 4), (2, 4), (5, 5)]);
    }
}
