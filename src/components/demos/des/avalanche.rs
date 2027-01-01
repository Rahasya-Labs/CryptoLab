use leptos::prelude::*;

use super::{KEY, block};
use crate::{
    algorithms::des_steps::{bit, halves},
    components::{
        bit_field::{Bit, BitField, Frame},
        panel::{Panel, RangeField},
        step_player::StepPlayer,
    },
};

const LAST: usize = 16;
const GAP: f32 = 0.75;

/// Which bits differ in each half after `round`, when bit `place` was flipped at the start.
fn difference(place: usize, in_key: bool, round: usize) -> (u64, u64) {
    let flip = 1_u64 << (63 - place);
    let (message, key) = if in_key { (0, flip) } else { (flip, 0) };
    let (a, b) = (
        halves(block(), KEY)[round],
        halves(block() ^ message, KEY ^ key)[round],
    );
    (a.0 ^ b.0, a.1 ^ b.1)
}

/// The halves cross over in each round, so the same squares are on top every second time.
fn frame(place: usize, in_key: bool, round: usize) -> Frame {
    let (left, right) = difference(place, in_key, round);
    let half = |value: u64, lower: bool| {
        (0..32).map(move |place| {
            let rows = if lower { 4.0 + GAP } else { 0.0 };
            Bit::at(place, 8, bit(value, 32, place)).moved(0.0, rows)
        })
    };
    let crossed = round % 2 == 1;
    let (first, second) = if crossed {
        (right, left)
    } else {
        (left, right)
    };
    Frame {
        bits: half(first, crossed).chain(half(second, !crossed)).collect(),
        labels: vec![
            (8.4, 1.5, "Left".to_string()),
            (8.4, 5.5 + GAP, "Right".to_string()),
        ],
        late: false,
    }
}

fn explain(place: usize, in_key: bool, round: usize) -> String {
    if in_key && place % 8 == 7 {
        return "This is a parity bit of the key. DES drops it, so nothing changes at all.".into();
    }
    let (left, right) = difference(place, in_key, round);
    let count = left.count_ones() + right.count_ones();
    let bits = if count == 1 {
        "bits differs"
    } else {
        "bits differ"
    };
    match round {
        0 if count == 0 => {
            "Before round 1 the two blocks are the same. Only the keys differ, by one bit.".into()
        }
        0 => format!("Before round 1, {count} of 64 {bits}."),
        1 => format!("After 1 round, {count} of 64 {bits}."),
        _ => format!("After {round} rounds, {count} of 64 {bits}."),
    }
}

/// Encrypts twice, with one bit flipped the second time, and shows where the two differ.
#[component]
pub fn AvalancheDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let chosen = RwSignal::new(1_u8);
    let in_key = RwSignal::new(false);
    let place = move || usize::from(chosen.get()) - 1;
    view! {
        <Panel id="des-avalanche" title="Flip one bit">
            <RangeField id="des-avalanche-bit" label="Bit to flip" min=1 max=64 value=chosen />
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=in_key
                    on:change:target=move |ev| in_key.set(ev.target().checked())
                />
                "Flip it in the key, not in the message"
            </label>
            <BitField
                columns=10.0
                rows=8.0 + GAP
                frame=Signal::derive(move || frame(place(), in_key.get(), step.get()))
                label="A 1 marks each place where the two blocks differ"
            />
            <p class="step-text">{move || explain(place(), in_key.get(), step.get())}</p>
            <StepPlayer step last=LAST />
            <p class="demo-note">
                "“Namaste!” is encrypted twice. A 1 marks each place where the two blocks differ."
            </p>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::read, *};

    #[test]
    fn the_squares_show_the_difference() {
        for round in 0..=LAST {
            let (left, right) = difference(5, false, round);
            assert_eq!(read(&frame(5, false, round).bits), (left << 32) | right);
        }
    }

    /// The lesson says about half, and that parity bits do nothing.
    #[test]
    fn one_bit_spreads_to_about_half() {
        let count = |place, in_key| {
            let (left, right) = difference(place, in_key, LAST);
            left.count_ones() + right.count_ones()
        };
        for place in 0..64 {
            assert!((18..=46).contains(&count(place, false)), "{place}");
            if place % 8 == 7 {
                assert_eq!(count(place, true), 0);
            } else {
                assert!((18..=46).contains(&count(place, true)), "{place}");
            }
        }
    }

    #[test]
    fn the_sentence_counts_the_squares() {
        for round in 0..=LAST {
            let count = read(&frame(0, false, round).bits).count_ones();
            let words = explain(0, false, round);
            assert!(
                words.contains(&format!(", {count} of 64 bits differ")),
                "{words}"
            );
        }
        assert!(explain(0, false, 0).ends_with("1 of 64 bits differs."));
        assert!(explain(0, false, 1).starts_with("After 1 round,"));
        assert!(explain(0, true, 0).contains("Only the keys differ"));
        assert!(explain(7, true, LAST).contains("parity bit"));
        assert!(!explain(7, false, LAST).contains("parity bit"));
    }
}
