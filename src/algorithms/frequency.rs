//! Counting letters, the oldest way to break a cipher.

use super::transposition::letters;

/// How often each letter A to Z appears.
pub fn counts(text: &str) -> [u32; 26] {
    let mut counts = [0; 26];
    for letter in letters(text) {
        counts[letter as usize - 'A' as usize] += 1;
    }
    counts
}

/// Letters in ordinary English, A to Z, in hundredths of a percent.
/// Peter Norvig, https://norvig.com/mayzner.html
pub const ENGLISH: [u16; 26] = [
    804, 148, 334, 382, 1249, 240, 187, 505, 757, 16, 54, 407, 251, 723, 764, 214, 12, 628, 651,
    928, 273, 105, 168, 23, 166, 9,
];

/// Our own message for practising on, long enough for the counts to show.
pub const WORKBENCH: &str = "The last train to the hills leaves at ten past nine. Do not take it. The man at the tea stall near the third gate has been told to watch for you, and he remembers every face. Wait until the rain gets heavier, then walk along the river to the old temple steps. A boat will be there before sunrise. Give the boatman the letter, not your name. When you reach the other side, send the green umbrella back with him, so that we know you are safe.";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counting_ignores_case_and_other_scripts() {
        let counted = counts("Aa, b नमस्ते é");
        assert_eq!(counted[..3], [2, 1, 0]);
        assert_eq!(counted.iter().sum::<u32>(), 3);
    }

    #[test]
    fn the_english_table_adds_up() {
        assert_eq!((ENGLISH[4], ENGLISH[25]), (1249, 9));
        let total: u16 = ENGLISH.iter().sum();
        assert!((9990..=10010).contains(&total), "{total}");
    }

    #[test]
    fn the_practice_message_looks_like_english() {
        let counted = counts(WORKBENCH);
        assert_eq!(counted.iter().sum::<u32>(), 341);
        let e_t_a = [4, 19, 0].map(|letter: usize| counted[letter]);
        assert_eq!(e_t_a, [58, 46, 32]);
        assert!(counted.iter().all(|&count| count <= 32 || count >= 46));
    }
}
