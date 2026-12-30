//! Ciphers that move letters without changing them. For teaching, not for protecting data.
//!
//! Each cipher is a reading order: the places of the message, in the order they are read.

/// Only the letters A to Z, in capitals.
pub fn letters(text: &str) -> Vec<char> {
    text.chars()
        .filter(char::is_ascii_alphabetic)
        .map(|letter| letter.to_ascii_uppercase())
        .collect()
}

/// Written along a rod in `around` rows, then read around it.
pub fn scytale_order(len: usize, around: usize) -> Vec<usize> {
    let around = around.max(1);
    let row = len.div_ceil(around);
    (0..row)
        .flat_map(|column| (column..len).step_by(row))
        .collect()
}

/// The row of a zigzag that each place falls on.
pub fn rail_of(place: usize, rails: usize) -> usize {
    if rails < 2 {
        return 0;
    }
    let place = place % (2 * (rails - 1));
    place.min(2 * (rails - 1) - place)
}

/// Written in a zigzag over `rails` rows, then read row by row.
pub fn rail_order(len: usize, rails: usize) -> Vec<usize> {
    (0..rails.max(1))
        .flat_map(|rail| (0..len).filter(move |&place| rail_of(place, rails) == rail))
        .collect()
}

/// The columns under a keyword, in the order they are read. Equal letters go left to right.
pub fn column_ranks(keyword: &str) -> Vec<usize> {
    let keyword = &letters(keyword);
    ('A'..='Z')
        .flat_map(|letter| (0..keyword.len()).filter(move |&column| keyword[column] == letter))
        .collect()
}

/// Written in rows under the keyword, then read down the columns.
pub fn column_order(len: usize, keyword: &str) -> Vec<usize> {
    let columns = column_ranks(keyword);
    if columns.is_empty() {
        return (0..len).collect();
    }
    let width = columns.len();
    columns
        .into_iter()
        .flat_map(|column| (column..len).step_by(width))
        .collect()
}

/// Reads the message in the given order.
pub fn rearrange<T: Clone>(message: &[T], order: &[usize]) -> Vec<T> {
    order.iter().map(|&place| message[place].clone()).collect()
}

/// Undoes [`rearrange`] with the same order.
pub fn restore<T: Clone>(moved: &[T], order: &[usize]) -> Vec<T> {
    let mut message = moved.to_vec();
    for (letter, &place) in moved.iter().zip(order) {
        message[place] = letter.clone();
    }
    message
}

/// A verse by Vedanta Desika, from the Paduka Sahasram, in four rows of eight syllables.
pub const VERSE: [&str; 32] = [
    "sthi", "rā", "ga", "sāṃ", "sa", "dā", "rā", "dhyā", "vi", "ha", "tā", "ka", "ta", "tā", "ma",
    "tā", "sa", "tpā", "du", "ke", "sa", "rā", "sā", "mā", "raṃ", "ga", "rā", "ja", "pa", "da",
    "nna", "ya",
];

/// The squares a chess knight visits to read the next verse out of [`VERSE`].
pub const KNIGHT_TOUR: [usize; 32] = [
    0, 10, 4, 14, 31, 21, 27, 17, 2, 12, 6, 23, 29, 19, 25, 8, 18, 24, 9, 3, 20, 30, 15, 5, 22, 7,
    13, 28, 11, 1, 16, 26,
];

#[cfg(test)]
mod tests {
    use super::*;

    fn encrypt(message: &str, order: fn(usize, usize) -> Vec<usize>, size: usize) -> String {
        rearrange(&letters(message), &order(message.len(), size))
            .iter()
            .collect()
    }

    fn columns(message: &str, keyword: &str) -> String {
        rearrange(&letters(message), &column_order(message.len(), keyword))
            .iter()
            .collect()
    }

    #[test]
    fn letters_keeps_only_a_to_z() {
        assert_eq!(letters("Hi, नमस्ते é 7b!"), ['H', 'I', 'B']);
    }

    /// https://en.wikipedia.org/wiki/Rail_fence_cipher
    #[test]
    fn rail_fence_example() {
        assert_eq!(
            encrypt("WEAREDISCOVEREDRUNATONCE", rail_order, 3),
            "WECRUOERDSOEERNTNEAIVDAC"
        );
    }

    /// https://en.wikipedia.org/wiki/Transposition_cipher
    #[test]
    fn columns_full_and_uneven() {
        assert_eq!(
            columns("WEAREDISCOVEREDFLEEATONCEQKJEU", "ZEBRAS"),
            "EVLNEACDTKESEAQROFOJDEECUWIREE"
        );
        assert_eq!(
            columns("WEAREDISCOVEREDFLEEATONCE", "zebras"),
            "EVLNACDTESEAROFODEECWIREE"
        );
    }

    /// Worked out with a separate Python script.
    #[test]
    fn scytale_full_and_uneven() {
        assert_eq!(encrypt("MEETMEATNINE", scytale_order, 3), "MMNEEIEANTTE");
        assert_eq!(encrypt("MEETMEATTEN", scytale_order, 3), "MMTEEEEANTT");
    }

    #[test]
    fn restore_undoes_every_order() {
        for len in 0..=40 {
            let message: Vec<usize> = (0..len).collect();
            let sizes = (0..=45).flat_map(|size| [scytale_order(len, size), rail_order(len, size)]);
            let keywords = ["", "नमस्ते", "A", "ZEBRAS", "BANANA"].map(|key| column_order(len, key));
            for order in sizes.chain(keywords) {
                assert_eq!(restore(&rearrange(&message, &order), &order), message);
            }
        }
    }

    #[test]
    fn knight_tour_is_legal() {
        let mut squares = KNIGHT_TOUR;
        squares.sort_unstable();
        assert!(squares.iter().copied().eq(0..32));
        for step in KNIGHT_TOUR.windows(2) {
            let down = (step[0] / 8).abs_diff(step[1] / 8);
            let across = (step[0] % 8).abs_diff(step[1] % 8);
            assert_eq!(down * across, 2, "{step:?}");
        }
    }

    /// Both verses in Devanagari: G. S. S. Murthy, "The Knight's Tour Problem and Rudrata's Verse",
    /// Resonance 25, 2020, figure 7. https://doi.org/10.1007/s12045-020-1026-7
    #[test]
    fn knight_tour_gives_the_second_verse() {
        assert_eq!(
            rearrange(&VERSE, &KNIGHT_TOUR).join(" "),
            "sthi tā sa ma ya rā ja tpā ga ta rā mā da ke ga vi \
             du raṃ ha sāṃ sa nna tā dā sā dhyā tā pa ka rā sa rā"
        );
    }
}
