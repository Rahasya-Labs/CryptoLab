//! Each letter's number is multiplied by `a`, then `b` is added, counting round the
//! alphabet of `m` letters.

use super::{
    base::Cipher,
    utils::{affine, modular_multiplicative_inverse},
};

pub struct AffineCipher {
    pub a: u8,
    pub b: u8,
    pub m: u8,
}

impl Cipher for AffineCipher {
    fn encrypt(&self, message: &str) -> String {
        affine(&message, self.a, self.b, self.m)
    }

    fn decrypt(&self, message: &str) -> String {
        let a_inv =
            modular_multiplicative_inverse(self.a, self.m).expect("a and m must be coprime");
        let m = self.m as u16;
        let b_inv = ((m - (a_inv as u16 * self.b as u16) % m) % m) as u8;
        affine(message, a_inv, b_inv, self.m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::hand::utils::modular_multiplicative_inverse;

    fn cipher(a: u8, b: u8) -> AffineCipher {
        AffineCipher { a, b, m: 26 }
    }

    /// https://en.wikipedia.org/wiki/Affine_cipher
    #[test]
    fn published_example() {
        assert_eq!(cipher(5, 8).encrypt("AFFINE CIPHER"), "IHHWVC SWFRCP");
        assert_eq!(cipher(5, 8).decrypt("IHHWVC SWFRCP"), "AFFINE CIPHER");
    }

    #[test]
    fn every_usable_key_gives_the_message_back() {
        let text = "Namaste, Duniya! नमस्ते é 🙂 xyz XYZ";
        for a in [1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25] {
            for b in 0..26 {
                let secret = cipher(a, b).encrypt(text);
                assert_eq!(cipher(a, b).decrypt(&secret), text, "a={a} b={b}");
            }
        }
    }

    #[test]
    fn only_numbers_with_no_shared_factor_have_an_inverse() {
        let usable: Vec<u8> = (0..26)
            .filter(|&a| modular_multiplicative_inverse(a, 26).is_some())
            .collect();
        assert_eq!(usable, [1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25]);
    }
}
