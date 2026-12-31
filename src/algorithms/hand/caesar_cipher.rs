//! Each letter moves a fixed number of places along the alphabet.

use super::{base::Cipher, utils::shift};

pub struct CaesarCipher {
    pub key: u8,
}

impl Cipher for CaesarCipher {
    fn encrypt(&self, message: &str) -> String {
        shift(message, self.key % 26)
    }

    fn decrypt(&self, message: &str) -> String {
        shift(message, 26 - self.key % 26)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// https://en.wikipedia.org/wiki/Caesar_cipher
    #[test]
    fn published_example() {
        let caesar = CaesarCipher { key: 23 };
        let plain = "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG";
        let secret = "QEB NRFZH YOLTK CLU GRJMP LSBO QEB IXWV ALD";
        assert_eq!(caesar.encrypt(plain), secret);
        assert_eq!(caesar.decrypt(secret), plain);
    }

    #[test]
    fn every_key_agrees_with_the_lesson_code() {
        let text = "Namaste, Duniya! नमस्ते é 🙂";
        for key in 0..=255 {
            let caesar = CaesarCipher { key };
            assert_eq!(
                caesar.encrypt(text),
                crate::algorithms::shift::encrypt(text, key)
            );
            assert_eq!(caesar.decrypt(&caesar.encrypt(text)), text);
        }
    }
}
