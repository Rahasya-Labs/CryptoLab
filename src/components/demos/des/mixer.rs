use leptos::prelude::*;

use super::{KEY, block};
use crate::{
    algorithms::{
        des_steps::{after_p, bit, halves, mix},
        hand::des::{E, round_keys},
    },
    components::{
        bit_field::{Bit, BitField, Frame},
        panel::{Panel, RangeField},
        step_player::StepPlayer,
    },
};

const LAST: usize = 4;

/// The first column of the round key.
const KEY_COLUMN: f32 = 7.5;

fn frame(step: usize, round: usize) -> Frame {
    let right = halves(block(), KEY)[round - 1].1;
    let key = round_keys(KEY)[round - 1];
    let mix = mix(right, key);
    let to = after_p();
    let data = (0..48).map(|place| {
        let (row, column) = (place / 6, place % 6);
        let from = usize::from(E[place]) - 1;
        // The outer squares of a row are the copies.
        let outer = column == 0 || column == 5;
        match step {
            0 => Bit::at(from, 4, bit(right, 32, from)).moved(1.0, 1.0),
            1 => Bit::at(place, 6, bit(right, 32, from))
                .moved(0.0, 1.0)
                .marked(outer),
            2 => Bit::at(place, 6, bit(mix.mixed, 48, place)).moved(0.0, 1.0),
            _ if outer => Bit::at(place, 6, bit(mix.mixed, 48, place))
                .moved(0.0, 1.0)
                .gone(true),
            _ => {
                let given = 4 * row + column - 1;
                let place = if step == 3 { given } else { to[given] };
                Bit::at(place, 4, bit(mix.substituted, 32, given)).moved(1.0, 1.0)
            }
        }
    });
    let key_bits = (0..48).map(|place| {
        let landed = step >= 2;
        let column = if landed { 0.0 } else { KEY_COLUMN };
        Bit::at(place, 6, bit(key, 48, place))
            .moved(column, 1.0)
            .gone(landed)
    });
    let key_name = (KEY_COLUMN, 0.0, format!("Round key {round}"));
    let labels = match step {
        0 => vec![(1.0, 0.0, "32 bits".to_string()), key_name],
        1 => vec![(0.0, 0.0, "48 bits".to_string()), key_name],
        2 => vec![(0.0, 0.0, "48 bits, mixed with the key".to_string())],
        3 => (1..=8)
            .map(|number| (6.0, number as f32, format!("S-box {number}")))
            .chain([(1.0, 0.0, "32 bits".to_string())])
            .collect(),
        _ => vec![(1.0, 0.0, "32 bits, shuffled".to_string())],
    };
    Frame {
        bits: key_bits.chain(data).collect(),
        labels,
        late: step == 2,
    }
}

fn explain(step: usize) -> &'static str {
    match step {
        0 => {
            "The copy of the right half, written in 8 rows of 4 bits. The round key has 8 rows of 6."
        }
        1 => {
            "Expand. Each row borrows a copy of the nearest bit from the row above and from the row below. Now it is 6 wide, like the key. The copies have a dashed edge."
        }
        2 => "Mix in the key. The round key lands on the bits and joins them with XOR.",
        3 => {
            "Substitute. Each row goes into its own S-box, a fixed table that gives 4 bits for 6. This is the step that no simple sum can copy."
        }
        _ => {
            "Shuffle. The 4 bits from each S-box move to different rows, so that they reach other S-boxes in the next round."
        }
    }
}

/// Inside the round function.
#[component]
pub fn MixerDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let round = RwSignal::new(1_u8);
    view! {
        <Panel id="des-mixer" title="Inside the round function">
            <RangeField id="des-mixer-round" label="Round" min=1 max=16 value=round />
            <BitField
                columns=13.5
                rows=9.0
                frame=Signal::derive(move || frame(step.get(), round.get().into()))
                label="The bits inside the round function, in 8 rows"
            />
            <p class="step-text">{move || explain(step.get())}</p>
            <StepPlayer step last=LAST />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read, *};
    use crate::algorithms::hand::des::{feistel, permute};

    #[test]
    fn the_squares_end_as_the_round_function() {
        for round in 1..=16 {
            let right = halves(block(), KEY)[round - 1].1;
            let key = round_keys(KEY)[round - 1];
            let data = |step| read(&frame(step, round).bits[48..]);
            assert_eq!(data(1), permute(right, 32, &E));
            assert_eq!(data(2), permute(right, 32, &E) ^ key);
            assert_eq!(data(LAST), feistel(right, key));
        }
    }

    /// The text says where the copies come from.
    #[test]
    fn copies_come_from_the_rows_beside() {
        for (place, from) in E.iter().enumerate() {
            let (row, from) = (place / 6, (usize::from(*from) - 1) / 4);
            let expected = match place % 6 {
                0 => (row + 7) % 8,
                5 => (row + 1) % 8,
                _ => row,
            };
            assert_eq!(from, expected);
        }
    }

    /// The text says so for all four bits of a box.
    #[test]
    fn a_box_spreads_to_four_rows() {
        let to = after_p();
        for number in 0..8 {
            let mut rows: Vec<usize> = (0..4).map(|n| to[4 * number + n] / 4).collect();
            rows.sort_unstable();
            rows.dedup();
            assert_eq!(rows.len(), 4);
            assert!(!rows.contains(&number));
        }
    }
}
