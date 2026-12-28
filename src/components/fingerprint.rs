//! The strip under each title: a picture of the title's SHA-256 value.

use leptos::prelude::*;

use crate::algorithms::sha256::digest;

/// The `(column, row)` of every filled cell: one column for each hex digit,
/// with its highest bit at the top.
fn filled_cells(digest: &[u8; 32]) -> Vec<(usize, usize)> {
    let digits = digest.iter().flat_map(|byte| [byte >> 4, byte & 0x0f]);
    digits
        .enumerate()
        .flat_map(|(column, digit)| {
            (0..4)
                .filter(move |row| digit & (0b1000 >> row) != 0)
                .map(move |row| (column, row))
        })
        .collect()
}

/// How many of the 256 squares differ between two fingerprints.
pub fn changed_squares(a: &[u8; 32], b: &[u8; 32]) -> u32 {
    difference(a, b).iter().map(|byte| byte.count_ones()).sum()
}

/// A digest-sized value with a filled square wherever `a` and `b` differ.
pub fn difference(a: &[u8; 32], b: &[u8; 32]) -> [u8; 32] {
    std::array::from_fn(|index| a[index] ^ b[index])
}

/// Draws the SHA-256 value of `text`, 64 hex digits wide and 4 bits high.
#[component]
pub fn Fingerprint(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! { <Squares digest=Signal::derive(move || digest(text.read().as_bytes())) /> }
}

/// Draws any 32-byte value in the same way.
#[component]
pub fn Squares(#[prop(into)] digest: Signal<[u8; 32]>) -> impl IntoView {
    let cells = move || {
        filled_cells(&digest.get())
            .into_iter()
            .map(|(column, row)| format!("M{column}.06 {row}.06h.88v.88h-.88z"))
            .collect::<String>()
    };

    view! {
        <svg class="fingerprint" viewBox="0 0 64 4" aria-hidden="true">
            <path d=cells />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_column_is_one_hex_digit() {
        // Hex digits a, 5, then zeros: 1010 and 0101 read from top to bottom.
        let mut digest = [0; 32];
        digest[0] = 0xa5;
        assert_eq!(filled_cells(&digest), [(0, 0), (0, 2), (1, 1), (1, 3)]);
    }

    #[test]
    fn the_last_digit_fills_the_last_column() {
        let mut digest = [0; 32];
        digest[31] = 0x01;
        assert_eq!(filled_cells(&digest), [(63, 3)]);
    }

    #[test]
    fn counts_the_squares_that_differ() {
        let mut other = [0; 32];
        other[0] = 0b1000_0001;
        other[31] = 0b0000_0100;
        assert_eq!(changed_squares(&[0; 32], &other), 3);
    }
}
