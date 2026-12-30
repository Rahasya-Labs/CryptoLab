use leptos::prelude::*;

use crate::{
    algorithms::{
        frequency::{WORKBENCH, counts},
        homophonic::encrypt,
    },
    components::{
        badge::{Badge, Status},
        letter_bars::{LetterBars, by_count, ranked},
        panel::{Panel, ResultField, TextField},
    },
};

/// The same message counted as letters and as numbers.
#[component]
pub fn HomophonesDemo() -> impl IntoView {
    let message = RwSignal::new(WORKBENCH.to_string());
    let numbers = Signal::derive(move || encrypt(&message.read()));
    let letter_bars = Signal::derive(move || ranked(&counts(&message.read())));
    let number_bars = move || {
        let numbers = numbers.read();
        let bars = (0..100_u8)
            .map(|number| {
                let count = numbers.iter().filter(|&&other| other == number).count();
                (format!("{number:02}"), count as u32)
            })
            .collect();
        by_count(bars)
    };
    let top = Signal::derive(move || letter_bars.read()[0].1);
    view! {
        <Panel id="homophones" title="Try it: flatten the counts">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "E has eleven numbers and T has nine, used in turn. Rare letters have one."
            </p>
            <TextField id="homophones-message" label="Message" value=message />
            <LetterBars title="The message, letter by letter" bars=letter_bars top />
            <LetterBars
                title="The ciphertext, number by number, on the same scale"
                bars=Signal::derive(number_bars)
                top
            />
            <ResultField
                id="homophones-result"
                label="Ciphertext"
                inputs="homophones-message"
                value=Signal::derive(move || {
                    let numbers: Vec<String> = numbers
                        .read()
                        .iter()
                        .map(|number| format!("{number:02}"))
                        .collect();
                    numbers.join(" ")
                })
            />
        </Panel>
    }
}
