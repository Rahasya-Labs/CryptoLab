use leptos::prelude::*;

use crate::{
    algorithms::number_theory::{fits, keys},
    components::{panel::Panel, step_player::StepPlayer},
};

/// A list of the letters A to Z. `value` is the letter's number.
fn letter_select(id: &'static str, label: &'static str, value: RwSignal<u32>) -> impl IntoView {
    let options = (0..26_u32)
        .map(|number| {
            view! {
                <option value=number.to_string() selected=move || value.get() == number>
                    {char::from(b'A' + number as u8).to_string()}
                </option>
            }
        })
        .collect_view();
    view! {
        <div>
            <label for=id>{label}</label>
            <select
                id=id
                on:change:target=move |ev| {
                    if let Ok(new) = ev.target().value().parse() {
                        value.set(new);
                    }
                }
            >
                {options}
            </select>
        </div>
    }
}

/// All 312 affine keys, thinned out by one guessed letter and then another.
#[component]
pub fn TwoLettersDemo() -> impl IntoView {
    // E written as C and T written as Z: the key is a = 5, b = 8.
    let first = (RwSignal::new(4_u32), RwSignal::new(2_u32));
    let second = (RwSignal::new(19_u32), RwSignal::new(25_u32));
    let step = RwSignal::new(0_usize);
    Effect::new(move |_| {
        for letter in [first.0, first.1, second.0, second.1] {
            letter.track();
        }
        step.set(0);
    });
    let left = move || -> Vec<(u32, u32)> {
        let guesses = [first, second];
        keys()
            .filter(|&key| {
                guesses
                    .iter()
                    .take(step.get())
                    .all(|(plain, cipher)| fits(key, plain.get(), cipher.get()))
            })
            .collect()
    };
    let said = move || {
        let left = left();
        let start = match step.get() {
            0 => "Before any guess".to_string(),
            1 => "After one guess".to_string(),
            _ => "After two guesses".to_string(),
        };
        match left.as_slice() {
            [] => format!("{start}, no key fits. One of the guesses must be wrong."),
            [(a, b)] => format!("{start}, one key is left: a = {a}, b = {b}."),
            _ if left.len() <= 4 => {
                let named: Vec<String> = left
                    .iter()
                    .map(|(a, b)| format!("a = {a}, b = {b}"))
                    .collect();
                format!("{start}, {} keys fit: {}.", left.len(), named.join("; "))
            }
            _ => format!("{start}, {} keys fit.", left.len()),
        }
    };
    // One row for each usable a, one column for each b.
    let cells = keys()
        .enumerate()
        .map(|(index, key)| {
            let on = move || left().contains(&key);
            view! {
                <rect
                    class:maths-on=on
                    x=(index % 26) * 20 + 30
                    y=(index / 26) * 20 + 18
                    width="17"
                    height="17"
                />
            }
        })
        .collect_view();
    let a_labels = keys()
        .step_by(26)
        .enumerate()
        .map(|(row, (a, _))| {
            view! {
                <text x="14" y=row * 20 + 31>
                    {a}
                </text>
            }
        })
        .collect_view();

    view! {
        <Panel id="two-letters" title="Try it: two guesses">
            <div class="maths-guesses">
                {letter_select("guess-plain-1", "First letter", first.0)}
                {letter_select("guess-cipher-1", "is written as", first.1)}
                {letter_select("guess-plain-2", "Second letter", second.0)}
                {letter_select("guess-cipher-2", "is written as", second.1)}
            </div>
            <svg class="maths-picture maths-keys" viewBox="0 0 552 262" role="img" aria-label=said>
                <text x="14" y="12">
                    "a"
                </text>
                <text x="290" y="12">
                    "b, from 0 to 25"
                </text>
                {a_labels}
                {cells}
            </svg>
            <p class="maths-words">{said}</p>
            <StepPlayer step last=2 />
        </Panel>
    }
}
