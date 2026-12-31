//! Rail Fence cipher is a transposition cipher: the characters stay the same, only their order changes.
//! link : <https://en.wikipedia.org/wiki/Rail_fence_cipher>
//!
//! The message is written in a zigzag over a number of rails, then read one rail at a time.
//!
//! # Example with 3 rails
//! ```text
//! H . . . o . . . !
//! . e . l . _ . o .
//! . . l . . . J . .
//! Hello_Jo!  ->  Ho!el_olJ
//! ```
//!
//! Every character moves, including spaces and punctuation.

use super::base::Cipher;

pub struct RailFenceCipher {
    pub rails: usize,
}

impl RailFenceCipher {
    // For a message of this length: which position is read 1st, 2nd, 3rd and so on
    fn order(&self, length: usize) -> Vec<usize> {
        assert!(self.rails > 0, "there must be at least one rail");
        // Down and back up again takes this many characters
        let cycle = (2 * (self.rails - 1)).max(1);

        let mut order: Vec<usize> = (0..length).collect();
        // The sort is stable, so positions on the same rail stay in order
        order.sort_by_key(|i| {
            let step = i % cycle;
            step.min(cycle - step)
        });
        order
    }
}

impl Cipher for RailFenceCipher {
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

    // Example from the Wikipedia article linked above
    #[test]
    fn known_example() {
        let cipher = RailFenceCipher { rails: 3 };
        let encrypted = "WECRLTEERDSOEEFEAOCAIVDEN";
        assert_eq!(cipher.encrypt("WEAREDISCOVEREDFLEEATONCE"), encrypted);
        assert_eq!(cipher.decrypt(encrypted), "WEAREDISCOVEREDFLEEATONCE");
    }

    #[test]
    fn decrypt_reverses_every_rail_count() {
        let message = "Namaste, दुनिया! 🙂";
        for rails in 1..=30 {
            let cipher = RailFenceCipher { rails };
            assert_eq!(cipher.decrypt(&cipher.encrypt(message)), message);
            assert_eq!(cipher.decrypt(&cipher.encrypt("")), "");
        }
    }
}
