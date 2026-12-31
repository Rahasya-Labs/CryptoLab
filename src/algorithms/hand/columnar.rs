//! Columnar Transposition cipher changes the order of characters using a keyword.
//! link : <https://en.wikipedia.org/wiki/Transposition_cipher#Columnar_transposition>
//!
//! The message is written row by row under the keyword. The columns are then read one at a time,
//! in the alphabetical order of the key letters. Equal letters are read from left to right.
//!
//! # Example with the key ZEBRAS
//! ```text
//! Z E B R A S
//! 6 3 2 4 1 5   <- reading order
//! W E A R E D
//! I S C O V E
//! R E D
//! WEAREDISCOVERED  ->  EVACDESERODEWIR
//! ```
//!
//! Every character moves, including spaces and punctuation. No padding is added.

use super::base::Cipher;

pub struct ColumnarCipher {
    pub key: String,
}

impl ColumnarCipher {
    // For a message of this length: which position is read 1st, 2nd, 3rd and so on
    fn order(&self, length: usize) -> Vec<usize> {
        let key: Vec<char> = self
            .key
            .chars()
            .filter(char::is_ascii_alphabetic)
            .map(|c| c.to_ascii_uppercase())
            .collect();
        assert!(!key.is_empty(), "key must contain at least one letter");

        let mut order: Vec<usize> = (0..length).collect();
        // Sort by key letter first, then by column so that equal letters stay left to right.
        // The sort is stable, so each column is read from top to bottom.
        order.sort_by_key(|i| {
            let column = i % key.len();
            (key[column], column)
        });
        order
    }
}

impl Cipher for ColumnarCipher {
    fn encrypt(&self, message: &str) -> String {
        let chars: Vec<char> = message.chars().collect();
        self.order(chars.len()).iter().map(|&i| chars[i]).collect()
    }

    fn decrypt(&self, message: &str) -> String {
        let chars: Vec<char> = message.chars().collect();
        let mut plain = chars.clone();
        for (&position, &c) in self.order(chars.len()).iter().zip(&chars) {
            plain[position] = c;
        }
        plain.into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher(key: &str) -> ColumnarCipher {
        ColumnarCipher {
            key: key.to_string(),
        }
    }

    // Irregular example from the Wikipedia article linked above
    #[test]
    fn known_example() {
        let plain = "WEAREDISCOVEREDFLEEATONCE";
        let encrypted = "EVLNACDTESEAROFODEECWIREE";
        assert_eq!(cipher("ZEBRAS").encrypt(plain), encrypted);
        assert_eq!(cipher("zebras").decrypt(encrypted), plain);
    }

    #[test]
    fn example_in_the_comment_and_repeated_letters() {
        assert_eq!(
            cipher("ZEBRAS").encrypt("WEAREDISCOVERED"),
            "EVACDESERODEWIR"
        );
        assert_eq!(cipher("ABA").encrypt("123456"), "143625");
    }

    #[test]
    fn decrypt_reverses_any_length() {
        let message = "Namaste, दुनिया! 🙂";
        for key in [
            "A",
            "KEY",
            "BALLOON",
            "a much longer key than the message itself",
        ] {
            assert_eq!(cipher(key).decrypt(&cipher(key).encrypt(message)), message);
            assert_eq!(cipher(key).decrypt(&cipher(key).encrypt("")), "");
        }
    }
}
