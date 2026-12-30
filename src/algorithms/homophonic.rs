//! A cipher that gives common letters several numbers. For teaching, not for protecting data.

use super::transposition::letters;

/// How many numbers each letter A to Z has. Common letters have more. 100 in total.
pub const HOMOPHONES: [u8; 26] = [
    8, 1, 3, 4, 11, 2, 2, 5, 7, 1, 1, 4, 3, 6, 7, 2, 1, 6, 7, 9, 3, 1, 2, 1, 2, 1,
];

/// The numbers, 0 to 99, that stand for a letter, counted from 0.
pub fn numbers(letter: usize) -> Vec<u8> {
    let before: u8 = HOMOPHONES[..letter].iter().sum();
    (before..before + HOMOPHONES[letter])
        .map(|place| ((37 * u32::from(place) + 11) % 100) as u8)
        .collect()
}

/// Uses each letter's numbers in turn. Everything outside A to Z is left out.
pub fn encrypt(text: &str) -> Vec<u8> {
    let mut used = [
        8, 1, 3, 4, 11, 2, 2, 5, 7, 1, 1, 4, 3, 6, 7, 2, 1, 6, 7, 9, 3, 1, 2, 1, 2, 1,
    ];
    letters(text)
        .into_iter()
        .map(|letter| {
            let letter = letter as usize - 'A' as usize;
            let numbers = numbers(letter);
            used[letter] += 1;
            numbers[(used[letter] - 1) % numbers.len()]
        })
        .collect()
}

/// Undoes [`encrypt`], in capitals. No demo needs it, so only the tests have it.
#[cfg(test)]
pub fn decrypt(message: &[u8]) -> String {
    let table: Vec<Vec<u8>> = (0..26).map(numbers).collect();
    message
        .iter()
        .filter_map(|number| {
            let letter = table.iter().position(|numbers| numbers.contains(number))?;
            Some(char::from(b'A' + letter as u8))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::{frequency::WORKBENCH, transposition::letters};

    #[test]
    fn all_hundred_numbers_are_used_once() {
        let mut all: Vec<u8> = (0..26).flat_map(numbers).collect();
        all.sort_unstable();
        assert!(all.into_iter().eq(0..100));
        assert_eq!(numbers(4).len(), 11);
    }

    #[test]
    fn homophones_round_trip() {
        let plain: String = letters(WORKBENCH).iter().collect();
        assert_eq!(decrypt(&encrypt(WORKBENCH)), plain);
        assert_eq!(decrypt(&encrypt("नमस्ते")), "");
    }

    #[test]
    fn the_counts_are_much_flatter() {
        let message = encrypt(WORKBENCH);
        let most = (0..100).map(|n| message.iter().filter(|&&m| m == n).count());
        assert_eq!(most.max(), Some(8));
    }
}
