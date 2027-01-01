//! The key an algorithm needs: a slider, a list, a grid of numbers or a word.

use leptos::prelude::*;

use crate::{
    components::panel::{ChoiceField, RangeField, WordField},
    library::{Algorithm, KeyField, Values, hex_key, word},
};

/// What the reader has chosen for one part of the key.
#[derive(Clone, Copy)]
pub enum KeyPart {
    Number(RwSignal<u8>),
    Word(RwSignal<String>),
    Hex(RwSignal<String>),
}

/// One part for each of the algorithm's fields, set to its first value.
pub fn key_parts(algorithm: &Algorithm) -> Vec<KeyPart> {
    let part = |values| match values {
        Values::Range { start, .. } | Values::Only { start, .. } | Values::Cell(start) => {
            KeyPart::Number(RwSignal::new(start))
        }
        Values::Word(start) => KeyPart::Word(RwSignal::new(start.to_string())),
        Values::Hex(start) => KeyPart::Hex(RwSignal::new(start.to_string())),
    };
    algorithm
        .keys
        .iter()
        .map(|field| part(field.values))
        .collect()
}

/// The key as the algorithm takes it. It follows what the reader chooses.
pub fn key_numbers(parts: Vec<KeyPart>) -> Signal<Vec<u8>> {
    let numbers = |part: &KeyPart| match part {
        KeyPart::Number(number) => vec![number.get()],
        KeyPart::Word(keyword) => word(&keyword.read()),
        KeyPart::Hex(digits) => hex_key(&digits.read()),
    };
    Signal::derive(move || parts.iter().flat_map(numbers).collect())
}

/// Every number a letter can have.
const LETTERS: [u8; 26] = {
    let mut numbers = [0; 26];
    let mut place = 0;
    while place < 26 {
        numbers[place] = place as u8;
        place += 1;
    }
    numbers
};

/// `named` puts the algorithm's name in each label, for a page that shows several.
#[component]
pub fn KeyFields(
    algorithm: &'static Algorithm,
    parts: Vec<KeyPart>,
    #[prop(optional)] named: bool,
) -> impl IntoView {
    let grid = matches!(
        algorithm.keys,
        [
            KeyField {
                values: Values::Cell(_),
                ..
            },
            ..
        ]
    );
    let fields = algorithm
        .keys
        .iter()
        .zip(parts)
        .map(|(field, part)| {
            let label = if named && !grid {
                format!("{} {}", algorithm.name, field.label.to_lowercase())
            } else {
                field.label.to_string()
            };
            let id = field.id;
            match (field.values, part) {
                (Values::Range { min, max, .. }, KeyPart::Number(value)) => {
                    view! { <RangeField id label min max value /> }.into_any()
                }
                (Values::Only { choices, .. }, KeyPart::Number(value)) => {
                    view! { <ChoiceField id label choices value /> }.into_any()
                }
                (Values::Cell(_), KeyPart::Number(value)) => view! {
                    <div>
                        <ChoiceField id label choices=&LETTERS value />
                    </div>
                }
                .into_any(),
                (_, KeyPart::Word(value)) => view! { <WordField id label value /> }.into_any(),
                (_, KeyPart::Hex(value)) => {
                    view! { <WordField id label most=16 value /> }.into_any()
                }
                (Values::Word(_) | Values::Hex(_), KeyPart::Number(_)) => {
                    unreachable!("see key_parts")
                }
            }
        })
        .collect_view();
    if grid {
        let legend = if named {
            format!("{} key", algorithm.name)
        } else {
            "Key".to_string()
        };
        view! {
            <fieldset class="key-grid">
                <legend>{legend}</legend>
                {fields}
            </fieldset>
        }
        .into_any()
    } else {
        fields.into_any()
    }
}
