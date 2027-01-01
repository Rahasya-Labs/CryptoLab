use leptos::prelude::*;

use super::{KEY, TEXT, block, hex};
use crate::{
    algorithms::{
        des_steps::{bit, halves, places},
        hand::des::{DesCipher, FP, IP},
    },
    components::{
        bit_field::{Bit, BitField, Frame},
        panel::Panel,
        step_player::StepPlayer,
    },
};

const LAST: usize = 5;

/// The space between the halves, in squares.
const GAP: f32 = 0.75;

fn frame(step: usize) -> Frame {
    let message = block();
    let all = halves(message, KEY);
    let (left, right) = all[16];
    let end = (left << 32) | right;
    let to_ip = places(&IP);
    let to_fp = places(&FP);
    // Each square is one bit of the message. Its place after the first shuffle never
    // changes during the rounds: there, only its value does.
    let bits = (0..64)
        .map(|from| {
            let shuffled = to_ip[from];
            let lower = if shuffled >= 32 { GAP } else { 0.0 };
            match step {
                0 => Bit::at(from, 8, bit(message, 64, from)),
                1 => Bit::at(shuffled, 8, bit(message, 64, from)),
                2 => Bit::at(shuffled, 8, bit(message, 64, from)).moved(0.0, lower),
                3 => Bit::at(shuffled, 8, bit(end, 64, shuffled)).moved(0.0, lower),
                _ => {
                    let swapped = (shuffled + 32) % 64;
                    let on = bit(end, 64, shuffled);
                    if step == 4 {
                        let lower = if swapped >= 32 { GAP } else { 0.0 };
                        Bit::at(swapped, 8, on).moved(0.0, lower)
                    } else {
                        Bit::at(to_fp[swapped], 8, on)
                    }
                }
            }
        })
        .collect();
    let labels = match step {
        0 => TEXT
            .iter()
            .enumerate()
            .map(|(row, &letter)| (8.4, row as f32, char::from(letter).to_string()))
            .collect(),
        2 | 3 => vec![
            (8.4, 1.5, "Left".to_string()),
            (8.4, 5.5 + GAP, "Right".to_string()),
        ],
        4 => vec![
            (8.4, 1.5, "Right".to_string()),
            (8.4, 5.5 + GAP, "Left".to_string()),
        ],
        5 => DesCipher { key: KEY }
            .encrypt_block(message)
            .to_be_bytes()
            .iter()
            .enumerate()
            .map(|(row, byte)| (8.4, row as f32, format!("{byte:02X}")))
            .collect(),
        _ => Vec::new(),
    };
    Frame {
        bits,
        labels,
        late: false,
    }
}

fn explain(step: usize) -> String {
    match step {
        0 => "The block: “Namaste!” is 8 letters, and each letter is one row of 8 bits.".into(),
        1 => "The first shuffle. Every bit moves to a fixed new place. Look: each column has become a row. No key is used, so this adds no secrecy.".into(),
        2 => "The block is cut into a left half and a right half, 32 bits each.".into(),
        3 => "Sixteen rounds later. The key has changed the bits again and again. The next section opens up a round.".into(),
        4 => "The two halves swap places.".into(),
        _ => format!(
            "The last shuffle undoes the first one. This is the encrypted block: {}.",
            hex(DesCipher { key: KEY }.encrypt_block(block()), 16)
        ),
    }
}

/// One block on its way through the whole of DES.
#[component]
pub fn JourneyDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    view! {
        <Panel id="des-journey" title="Follow one block">
            <BitField
                columns=10.0
                rows=8.0 + GAP
                frame=Signal::derive(move || frame(step.get()))
                label="The 64 bits of one block, in 8 rows of 8"
            />
            <p class="step-text">{move || explain(step.get())}</p>
            <StepPlayer step last=LAST />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read, *};

    #[test]
    fn the_squares_end_as_the_encrypted_block() {
        assert_eq!(read(&frame(0).bits), block());
        let (left, right) = halves(block(), KEY)[0];
        for step in [1, 2] {
            assert_eq!(read(&frame(step).bits), (left << 32) | right);
        }
        let end = DesCipher { key: KEY }.encrypt_block(block());
        assert_eq!(read(&frame(LAST).bits), end);
    }

    /// The text says that columns become rows.
    #[test]
    fn a_column_becomes_a_row() {
        let (before, after) = (frame(0).bits, frame(1).bits);
        for column in 0..8 {
            let rows: Vec<f32> = (0..64)
                .filter(|&i| before[i].column == column as f32)
                .map(|i| after[i].row)
                .collect();
            assert!(rows.iter().all(|&row| row == rows[0]));
        }
    }

    /// The result was worked out with OpenSSL, by way of Python's `cryptography`.
    #[test]
    fn the_last_sentence_gives_the_encrypted_block() {
        let words = explain(LAST).replace('\u{a0}', "");
        assert!(words.contains("3076512F4AAEBED1"), "{words}");
        for step in 0..LAST {
            assert!(!explain(step).contains("encrypted block"), "{step}");
            assert_ne!(explain(step), explain(step + 1));
        }
    }

    #[test]
    fn the_names_beside_the_squares_follow_the_halves() {
        let names = |step| -> Vec<String> {
            frame(step)
                .labels
                .into_iter()
                .map(|label| label.2)
                .collect()
        };
        assert_eq!(names(0).concat(), "Namaste!");
        assert_eq!(names(2), ["Left", "Right"]);
        assert_eq!(names(4), ["Right", "Left"]);
        assert_eq!(names(LAST).concat(), "3076512F4AAEBED1");
    }
}
