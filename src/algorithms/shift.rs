//! The shift (Caesar) cipher. Historical and trivially breakable.

fn shift(text: &str, amount: u8) -> String {
    let rotate = |letter: char, first: u8| char::from(first + (letter as u8 - first + amount) % 26);
    text.chars()
        .map(|c| match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        })
        .collect()
}

/// Moves the letters A to Z forward by `key` places. Everything else is unchanged.
pub fn encrypt(text: &str, key: u8) -> String {
    shift(text, key % 26)
}

/// Undoes [`encrypt`] with the same key.
pub fn decrypt(text: &str, key: u8) -> String {
    shift(text, 26 - key % 26)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_moves_letters_and_keeps_case() {
        assert_eq!(encrypt("Hello, xyz!", 3), "Khoor, abc!");
    }

    #[test]
    fn shift_leaves_other_scripts_unchanged() {
        assert_eq!(encrypt("नमस्ते é 🙂", 3), "नमस्ते é 🙂");
    }

    #[test]
    fn decrypt_reverses_every_key() {
        for key in 0..=255 {
            assert_eq!(
                decrypt(&encrypt("Namaste, Duniya", key), key),
                "Namaste, Duniya"
            );
        }
    }
}
