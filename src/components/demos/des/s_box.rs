use leptos::prelude::*;

use super::{KEY, block};
use crate::{
    algorithms::{
        des_steps::{halves, mix, s_box, six_bits},
        hand::des::{S, round_keys},
    },
    components::panel::{Panel, RangeField},
};

/// What goes into the chosen S-box in round 1.
fn start(number: usize) -> u8 {
    let mixed = mix(halves(block(), KEY)[0].1, round_keys(KEY)[0]).mixed;
    six_bits(mixed, number)
}

fn explain(number: usize, six: u8) -> String {
    let (row, column, found) = s_box(number, six);
    format!(
        "{six:06b}: the outer bits {}{} give row {row}. The inner bits {:04b} give column {column}. The number there is {found}, so {found:04b} comes out.",
        six >> 5,
        six & 1,
        (six >> 1) & 0b1111
    )
}

/// Looks up six bits in an S-box. The reader can flip them.
#[component]
pub fn SBoxDemo() -> impl IntoView {
    let chosen = RwSignal::new(1_u8);
    let number = move || usize::from(chosen.get()) - 1;
    let six = RwSignal::new(start(0));
    Effect::new(move |_| six.set(start(number())));
    let bits = (0..6)
        .map(|place| {
            let on = move || six.get() & (0b10_0000 >> place) != 0;
            view! {
                <button
                    type="button"
                    class="bit"
                    aria-label=format!("Bit {}", place + 1)
                    aria-pressed=move || on().to_string()
                    on:click=move |_| six.update(|six| *six ^= 0b10_0000 >> place)
                >
                    {move || if on() { "1" } else { "0" }}
                </button>
            }
        })
        .collect_view();
    let here = Memo::new(move |_| {
        let (row, column, _) = s_box(number(), six.get());
        (row, column)
    });
    let head = (0..16)
        .map(|column| view! { <th scope="col">{column}</th> })
        .collect_view();
    let rows = (0..4)
        .map(|row| {
            let cells = (0..16)
                .map(|column| {
                    view! {
                        <td class:here=move || {
                            here.get() == (row, column)
                        }>{move || S[number()][row * 16 + column]}</td>
                    }
                })
                .collect_view();
            view! {
                <tr>
                    <th scope="row">{row}</th>
                    {cells}
                </tr>
            }
        })
        .collect_view();
    view! {
        <Panel id="des-s-box" title="Try it: look up an S-box">
            <RangeField id="des-s-box-number" label="S-box" min=1 max=8 value=chosen />
            <p class="demo-label" id="des-s-box-bits">
                "Six bits go in. Press one to flip it."
            </p>
            <div class="bits six-bits" role="group" aria-labelledby="des-s-box-bits">
                {bits}
            </div>
            <div class="grid-scroll" tabindex="0" role="region" aria-label="The table of this S-box">
                <table class="square s-box">
                    <thead>
                        <tr>
                            <td></td>
                            {head}
                        </tr>
                    </thead>
                    <tbody>{rows}</tbody>
                </table>
            </div>
            <p class="step-text" aria-live="polite">
                {move || explain(number(), six.get())}
            </p>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Box 1 and 011000 in the worked example of J. Orlin Grabbe.
    #[test]
    fn the_sentence_follows_the_lookup() {
        assert_eq!(
            explain(0, 0b01_1000),
            "011000: the outer bits 00 give row 0. The inner bits 1100 give column 12. The number there is 5, so 0101 comes out."
        );
    }

    /// The lesson says that one flipped bit changes at least two that come out.
    #[test]
    fn one_flipped_bit_changes_two_or_more() {
        for number in 0..8 {
            for six in 0..64_u8 {
                for place in 0..6 {
                    let (a, b) = (s_box(number, six).2, s_box(number, six ^ (1 << place)).2);
                    assert!((a ^ b).count_ones() >= 2);
                }
            }
        }
    }
}
