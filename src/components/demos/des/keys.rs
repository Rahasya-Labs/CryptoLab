use leptos::prelude::*;

use super::{KEY, hex};
use crate::{
    algorithms::{
        des_steps::bit,
        hand::des::{PC1, PC2, ROTATIONS, round_keys},
    },
    components::{
        bit_field::{Bit, BitField, Frame},
        panel::{Panel, RangeField},
        step_player::StepPlayer,
    },
};

const LAST: usize = 4;

/// The space between the two halves of the key, in squares.
const GAP: f32 = 0.75;

/// How many places the halves have turned by the end of `round`, in all.
fn turned(round: usize) -> usize {
    ROTATIONS[..round].iter().sum::<u32>() as usize
}

fn frame(step: usize, round: usize) -> Frame {
    // PC-1 and PC-2 leave bits out, so a bit may have no place to go.
    let after = |table: &[u8], from: usize| table.iter().position(|&b| usize::from(b) == from + 1);
    let bits = (0..64)
        .map(|from| {
            let on = bit(KEY, 64, from);
            let start = Bit::at(from, 8, on);
            let Some(place) = after(&PC1, from) else {
                return start.marked(true).gone(step > 0);
            };
            let (half, place) = (place / 28, place % 28);
            let place = if step >= 3 {
                (place + 28 - turned(round)) % 28
            } else {
                place
            };
            match step {
                0 | 1 => start,
                2 | 3 => Bit::at(place, 7, on).moved(0.0, half as f32 * (4.0 + GAP)),
                _ => match after(&PC2, 28 * half + place) {
                    Some(place) => Bit::at(place, 6, on),
                    None => Bit::at(place, 7, on)
                        .moved(0.0, half as f32 * (4.0 + GAP))
                        .gone(true),
                },
            }
        })
        .collect();
    let labels = match step {
        2 | 3 => vec![
            (7.4, 1.5, "Half C".to_string()),
            (7.4, 5.5 + GAP, "Half D".to_string()),
        ],
        LAST => vec![(6.4, 3.5, format!("Round key {round}"))],
        _ => Vec::new(),
    };
    Frame {
        bits,
        labels,
        late: false,
    }
}

fn explain(step: usize, round: usize) -> String {
    match step {
        0 => "The key: 64 bits. The last bit in each row, with a dashed edge, is a parity bit. It is only there to catch typing and copying mistakes.".into(),
        1 => "The 8 parity bits are dropped. 56 bits are left, and only they are secret.".into(),
        2 => "A shuffle called PC-1 deals them into two halves, C and D, of 28 bits each.".into(),
        3 => {
            let now = ROTATIONS[round - 1];
            let places = if now == 1 { "place" } else { "places" };
            format!(
                "Each half turns to the left, and bits that fall off the front join the end. Round {round} turns {now} {places}. Since the start it makes {} in all{}.",
                turned(round),
                if round == 16 { ", a full turn" } else { "" }
            )
        }
        _ => format!(
            "PC-2 picks 48 of the 56 bits and shuffles them. This is round key {round}: {}.",
            hex(round_keys(KEY)[round - 1], 12)
        ),
    }
}

/// How one key becomes sixteen round keys.
#[component]
pub fn KeysDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let round = RwSignal::new(1_u8);
    let number = move || usize::from(round.get());
    view! {
        <Panel id="des-keys" title="Make a round key">
            <RangeField id="des-keys-round" label="Round" min=1 max=16 value=round />
            <BitField
                columns=10.0
                rows=8.0 + GAP
                frame=Signal::derive(move || frame(step.get(), number()))
                label="The bits of the key"
            />
            <p class="step-text">{move || explain(step.get(), number())}</p>
            <StepPlayer step last=LAST />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read, *};
    use crate::algorithms::hand::des::permute;

    #[test]
    fn the_squares_end_as_the_round_key() {
        for round in 1..=16 {
            assert_eq!(read(&frame(0, round).bits), KEY);
            assert_eq!(read(&frame(2, round).bits), permute(KEY, 64, &PC1));
            assert_eq!(read(&frame(LAST, round).bits), round_keys(KEY)[round - 1]);
        }
    }

    #[test]
    fn sixteen_rounds_make_a_full_turn() {
        assert_eq!((turned(1), turned(16)), (1, 28));
    }

    /// Round keys 1 and 16 of the worked example by J. Orlin Grabbe.
    #[test]
    fn the_last_sentence_gives_the_published_round_key() {
        for (round, key) in [(1, "1B02EFFC7072"), (16, "CB3D8B0E17F5")] {
            let words = explain(LAST, round).replace('\u{a0}', "");
            assert!(
                words.ends_with(&format!("round key {round}: {key}.")),
                "{words}"
            );
        }
    }

    /// FIPS 46-3: rounds 1, 2, 9 and 16 turn one place, the others two.
    #[test]
    fn the_sentence_counts_the_turns() {
        let mut total = 0;
        for round in 1..=16 {
            let one = [1, 2, 9, 16].contains(&round);
            total += if one { 1 } else { 2 };
            let turns = if one { "1 place." } else { "2 places." };
            let words = explain(3, round);
            assert!(
                words.contains(&format!("Round {round} turns {turns}")),
                "{words}"
            );
            assert!(
                words.contains(&format!("it makes {total} in all")),
                "{words}"
            );
            assert_eq!(words.contains("a full turn"), round == 16);
        }
    }
}
