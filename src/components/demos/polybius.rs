use leptos::prelude::*;

use crate::{
    algorithms::{
        polybius::{encode, pair},
        transposition::letters,
    },
    components::{
        panel::{Panel, ResultField, TextField},
        step_player::StepPlayer,
    },
};

/// The letters in the square. I and J share one place.
const SQUARE: [&str; 25] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z",
];

/// Five torches, with the first `lit` of them raised.
fn torches(side: &'static str, lit: impl Fn() -> u8 + Copy + Send + 'static) -> impl IntoView {
    let row = (1..=5)
        .map(|torch| view! { <span class="torch" class:torch-lit=move || torch <= lit()></span> })
        .collect_view();
    view! {
        <p class="torches">
            <span>{side} ": " <strong>{lit}</strong></span>
            <span class="torch-row" aria-hidden="true">
                {row}
            </span>
        </p>
    }
}

/// Letters sent as numbers of torches.
#[component]
pub fn PolybiusDemo() -> impl IntoView {
    let message = RwSignal::new("Namaste".to_string());
    let step = RwSignal::new(0_usize);
    let pairs = Signal::derive(move || encode(&message.read()));
    Effect::new(move |_| {
        pairs.track();
        step.set(0);
    });
    let now = Signal::derive(move || pairs.read().get(step.get()).copied().unwrap_or((0, 0)));
    let cells = SQUARE
        .chunks(5)
        .zip(0..)
        .map(|(row, first)| {
            let cells = row
                .iter()
                .zip(0..)
                .map(|(&letter, column)| {
                    let here = pair(first * 5 + column);
                    view! { <td class:here=move || now.get() == here>{letter}</td> }
                })
                .collect_view();
            view! {
                <tr>
                    <th scope="row">{first + 1}</th>
                    {cells}
                </tr>
            }
        })
        .collect_view();
    let says = move || match letters(&message.read()).get(step.get()) {
        Some(letter) => {
            let (row, column) = now.get();
            format!("{letter} is in row {row}, column {column}.")
        }
        None => "Type a message with the letters A to Z.".to_string(),
    };
    view! {
        <Panel id="polybius" title="Try it: signal with torches">
            <p class="demo-status">
                "Torches on the left give the row. Torches on the right give the column."
            </p>
            <TextField id="polybius-message" label="Message" value=message />
            <div class="signal">
                <table class="square">
                    <caption class="visually-hidden">"The alphabet in five rows of five"</caption>
                    <thead>
                        <tr>
                            <td></td>
                            {(1..=5).map(|column| view! { <th scope="col">{column}</th> }).collect_view()}
                        </tr>
                    </thead>
                    <tbody>{cells}</tbody>
                </table>
                <div>
                    <p class="step-text">{says}</p>
                    {torches("Left", move || now.get().0)}
                    {torches("Right", move || now.get().1)}
                </div>
            </div>
            <StepPlayer step last=Signal::derive(move || pairs.read().len().saturating_sub(1)) />
            <ResultField
                id="polybius-result"
                label="The whole message"
                inputs="polybius-message"
                value=Signal::derive(move || {
                    let pairs = pairs.read();
                    let pairs: Vec<String> = pairs.iter().map(|(r, c)| format!("{r}{c}")).collect();
                    pairs.join(" ")
                })
            />
        </Panel>
    }
}
