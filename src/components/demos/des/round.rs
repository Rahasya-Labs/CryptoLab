use leptos::prelude::*;

use super::{KEY, block, hex};
use crate::{
    algorithms::{
        des_steps::{bit, halves},
        hand::des::{feistel, round_keys},
    },
    components::{
        bit_field::{Bit, BitField, Frame},
        panel::{Panel, RangeField},
        step_player::StepPlayer,
    },
};

const LAST: usize = 8;

/// The first columns of the three places where a half can be.
const LEFT: f32 = 0.0;
const MIDDLE: f32 = 5.0;
const RIGHT: f32 = 10.0;

/// Steps 0 to 4 do one round. Steps 5 to 8 undo it.
fn frame(step: usize, round: usize) -> Frame {
    let (left, right) = halves(block(), KEY)[round - 1];
    let mixed = feistel(right, round_keys(KEY)[round - 1]);
    let half = |value: u64, column: f32, gone: bool| {
        (0..32).map(move |place| {
            Bit::at(place, 4, bit(value, 32, place))
                .moved(column, 1.0)
                .gone(gone)
        })
    };
    let crossed = step == 4;
    let (l_value, l_place) = (
        if (3..8).contains(&step) {
            left ^ mixed
        } else {
            left
        },
        if crossed { RIGHT } else { LEFT },
    );
    let (copy, copy_place, copy_gone) = match step {
        0 | 5 => (right, RIGHT, true),
        1 | 6 => (right, MIDDLE, false),
        2 | 7 => (mixed, MIDDLE, false),
        3 | 8 => (mixed, LEFT, true),
        _ => (right, LEFT, true),
    };
    let bits = half(copy, copy_place, copy_gone)
        .chain(half(l_value, l_place, false))
        .chain(half(right, if crossed { LEFT } else { RIGHT }, false))
        .collect();
    let name = |column: f32, text: &str| (column, 0.0, text.to_string());
    let labels = match step {
        0 => vec![name(LEFT, "Left"), name(RIGHT, "Right")],
        1 => vec![
            name(LEFT, "Left"),
            name(MIDDLE, "Copy"),
            name(RIGHT, "Right"),
        ],
        2 => vec![
            name(LEFT, "Left"),
            name(MIDDLE, "Mixed"),
            name(RIGHT, "Right"),
        ],
        3 => vec![name(LEFT, "Left, changed"), name(RIGHT, "Right")],
        4 => vec![name(LEFT, "New left"), name(RIGHT, "New right")],
        5 => vec![name(LEFT, "Changed"), name(RIGHT, "Right")],
        6 => vec![
            name(LEFT, "Changed"),
            name(MIDDLE, "Copy"),
            name(RIGHT, "Right"),
        ],
        7 => vec![
            name(LEFT, "Changed"),
            name(MIDDLE, "Mixed"),
            name(RIGHT, "Right"),
        ],
        _ => vec![name(LEFT, "Left again"), name(RIGHT, "Right")],
    };
    Frame {
        bits,
        labels,
        late: matches!(step, 3 | 8),
    }
}

fn explain(step: usize, round: usize) -> String {
    let (left, right) = halves(block(), KEY)[round - 1];
    let key = round_keys(KEY)[round - 1];
    match step {
        0 => format!(
            "Before round {round}. Left: {}. Right: {}.",
            hex(left, 8),
            hex(right, 8)
        ),
        1 => "A copy of the right half slides out. The right half itself does not change.".into(),
        2 => format!(
            "The round function mixes the copy with round key {round}: {}.",
            hex(key, 12)
        ),
        3 => "The mixed copy lands on the left half and is joined to it with XOR: equal bits give 0, different bits give 1.".into(),
        4 => "The halves cross over. The old right half is the new left half. The round is done.".into(),
        5 => "Now undo it. First the halves cross back.".into(),
        6 => "The right half was never changed, so the same copy can be made again.".into(),
        7 => "The same copy and the same round key give the same mixed bits. Without the key, nobody can make them.".into(),
        _ => format!(
            "XOR with the same bits a second time cancels the first. The left half is back: {}.",
            hex(left, 8)
        ),
    }
}

/// One round of the Feistel network, done and then undone.
#[component]
pub fn RoundDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let round = RwSignal::new(1_u8);
    let number = move || usize::from(round.get());
    view! {
        <Panel id="des-round" title="One round, done and undone">
            <RangeField id="des-round-number" label="Round" min=1 max=16 value=round />
            <BitField
                columns=14.0
                rows=9.0
                frame=Signal::derive(move || frame(step.get(), number()))
                label="The left half and the right half of the block, 32 bits each"
            />
            <p class="step-text">{move || explain(step.get(), number())}</p>
            <StepPlayer step last=LAST />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read, *};

    /// The squares that start at `column`, as a number.
    fn half(frame: &Frame, column: f32) -> u64 {
        let bits: Vec<Bit> = frame
            .bits
            .iter()
            .filter(|bit| (column..column + 4.0).contains(&bit.column))
            .copied()
            .collect();
        read(&bits)
    }

    #[test]
    fn every_round_is_done_and_undone() {
        let states = halves(block(), KEY);
        for round in 1..=16 {
            let at = |step| {
                let frame = frame(step, round);
                (half(&frame, LEFT), half(&frame, RIGHT))
            };
            assert_eq!(at(0), states[round - 1]);
            assert_eq!(at(4), states[round]);
            assert_eq!(at(LAST), states[round - 1]);
        }
    }

    /// The sentences give the values that the squares show.
    #[test]
    fn the_sentences_agree_with_the_squares() {
        for round in 1..=16 {
            let start = frame(0, round);
            let (left, right) = (half(&start, LEFT), half(&start, RIGHT));
            let first = explain(0, round);
            assert!(first.starts_with(&format!("Before round {round}.")));
            assert!(first.contains(&format!("Left: {}.", hex(left, 8))));
            assert!(first.contains(&format!("Right: {}.", hex(right, 8))));
            let last = explain(LAST, round);
            assert!(last.ends_with(&format!("is back: {}.", hex(left, 8))));
        }
    }

    /// Round keys 1 and 16 of the worked example by J. Orlin Grabbe.
    #[test]
    fn the_sentence_names_the_published_round_key() {
        for (round, key) in [(1, "1B02EFFC7072"), (16, "CB3D8B0E17F5")] {
            let words = explain(2, round).replace('\u{a0}', "");
            assert!(
                words.ends_with(&format!("round key {round}: {key}.")),
                "{words}"
            );
        }
    }
}
