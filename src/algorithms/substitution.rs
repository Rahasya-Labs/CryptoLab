//! Ciphers that swap each letter for a fixed partner. For teaching, not for protecting data.

/// The cipher letter, `A` to `Z`, for each plain letter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alphabet(pub [u8; 26]);

impl Alphabet {
    /// The keyword's letters without repeats, then the rest of the alphabet.
    pub fn from_keyword(keyword: &str) -> Self {
        let mut alphabet = Vec::with_capacity(26);
        for letter in keyword.bytes().chain(b'A'..=b'Z') {
            let letter = letter.to_ascii_uppercase();
            if letter.is_ascii_uppercase() && !alphabet.contains(&letter) {
                alphabet.push(letter);
            }
        }
        Self(std::array::from_fn(|place| alphabet[place]))
    }

    /// The alphabet backwards.
    pub fn atbash() -> Self {
        Self(std::array::from_fn(|place| b'Z' - place as u8))
    }

    /// Keeps capitals and small letters. Everything outside A to Z is unchanged.
    pub fn encrypt(&self, text: &str) -> String {
        swap(&self.0, text)
    }

    /// Undoes [`Alphabet::encrypt`].
    pub fn decrypt(&self, text: &str) -> String {
        let mut back = [0; 26];
        for (plain, &cipher) in (b'A'..=b'Z').zip(&self.0) {
            back[usize::from(cipher - b'A')] = plain;
        }
        swap(&back, text)
    }
}

fn swap(partners: &[u8; 26], text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'A'..='Z' => char::from(partners[c as usize - 'A' as usize]),
            'a'..='z' => char::from(partners[c as usize - 'a' as usize].to_ascii_lowercase()),
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// https://en.wikipedia.org/wiki/Substitution_cipher
    #[test]
    fn keyword_examples() {
        let message = "FLEE AT ONCE. WE ARE DISCOVERED!";
        for (keyword, expected) in [
            ("zebras", "SIAA ZQ LKBA. VA ZOA RFPBLUAOAR!"),
            ("grandmother", "MCDD GS JIAD. WD GPD NHQAJVDPDN!"),
        ] {
            let alphabet = Alphabet::from_keyword(keyword);
            assert_eq!(alphabet.encrypt(message), expected);
            assert_eq!(alphabet.decrypt(expected), message);
        }
    }

    #[test]
    fn atbash_undoes_itself() {
        let atbash = Alphabet::atbash();
        assert_eq!(atbash.encrypt("Namaste, नमस्ते"), "Mznzhgv, नमस्ते");
        assert_eq!(atbash.encrypt("Mznzhgv"), "Namaste");
    }

    #[test]
    fn odd_keywords_still_give_26_letters() {
        for keyword in ["", "नमस्ते", "zzzz", "a1b2"] {
            let mut letters = Alphabet::from_keyword(keyword).0;
            letters.sort_unstable();
            assert!(letters.into_iter().eq(b'A'..=b'Z'), "{keyword}");
        }
    }
}
