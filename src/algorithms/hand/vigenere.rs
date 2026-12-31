//! Vigenere cipher shifts each letter by a different amount, taken from a repeating keyword.
//! link : <https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher>
//!
//! # Formula:
//! ## Encryption
//! ```text
//! E(x_i) = (x_i + k_i) mod 26
//! ```
//!
//! ## Decryption
//! ```text
//! D(x_i) = (x_i - k_i) mod 26
//! ```

use super::{base::Cipher, utils::vigenere};

pub struct VigenereCipher {
    pub key: String,
}

impl Cipher for VigenereCipher {
    fn encrypt(&self, message: &str) -> String {
        vigenere(message, &self.key, false)
    }

    fn decrypt(&self, message: &str) -> String {
        vigenere(message, &self.key, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher(key: &str) -> VigenereCipher {
        VigenereCipher {
            key: key.to_string(),
        }
    }

    // Example from the Wikipedia article linked above
    #[test]
    fn known_example() {
        assert_eq!(cipher("LEMON").encrypt("ATTACKATDAWN"), "LXFOPVEFRNHR");
        assert_eq!(cipher("LEMON").decrypt("LXFOPVEFRNHR"), "ATTACKATDAWN");
    }

    #[test]
    fn keeps_case_and_skips_non_letters() {
        assert_eq!(
            cipher("lemon").encrypt("Attack at dawn!"),
            "Lxfopv ef rnhr!"
        );
    }

    #[test]
    fn ignores_non_letters_in_key() {
        assert_eq!(cipher("Le mon-1").encrypt("ATTACKATDAWN"), "LXFOPVEFRNHR");
    }
}
