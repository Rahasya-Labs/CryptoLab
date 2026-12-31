//! The alphabet is written backwards: A as Z, B as Y, and so on.

use super::{base::Cipher, utils::reverse};

pub struct Atbash {}

impl Cipher for Atbash {
    fn encrypt(&self, message: &str) -> String {
        reverse(message)
    }

    fn decrypt(&self, message: &str) -> String {
        reverse(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swaps_the_alphabet_end_for_end() {
        assert_eq!(Atbash {}.encrypt("Namaste, नमस्ते"), "Mznzhgv, नमस्ते");
        assert_eq!(Atbash {}.decrypt("Mznzhgv"), "Namaste");
    }
}
