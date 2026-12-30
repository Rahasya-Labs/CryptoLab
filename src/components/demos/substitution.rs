use leptos::prelude::*;

use crate::{
    algorithms::substitution::Alphabet,
    components::{
        badge::{Badge, Status},
        panel::{Panel, ResultField, TextField},
    },
};

/// Mixes the alphabet with a keyword, or turns it backwards.
#[component]
pub fn SubstitutionDemo() -> impl IntoView {
    let message = RwSignal::new("The mangoes are ripe".to_string());
    let keyword = RwSignal::new("YAMUNA".to_string());
    let backwards = RwSignal::new(false);
    let alphabet = Signal::derive(move || {
        if backwards.get() {
            Alphabet::atbash()
        } else {
            Alphabet::from_keyword(&keyword.read())
        }
    });
    let pairs = (0..26_u8)
        .map(|place| {
            view! {
                <span class="letter-pair">
                    <span>{char::from(b'A' + place)}</span>
                    <strong>{move || char::from(alphabet.read().0[usize::from(place)])}</strong>
                </span>
            }
        })
        .collect_view();
    let label = move || {
        let letters: Vec<String> = alphabet
            .read()
            .0
            .iter()
            .map(|&l| char::from(l).to_string())
            .collect();
        format!("The letters A to Z are written as {}", letters.join(" "))
    };
    view! {
        <Panel id="substitution" title="Try it: mix the alphabet">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "The keyword comes first, without repeated letters. The rest of the alphabet follows."
            </p>
            <TextField id="substitution-message" label="Message" value=message />
            <div class="block-field">
                <label for="substitution-key">"Keyword"</label>
                <input
                    id="substitution-key"
                    type="text"
                    maxlength="26"
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=keyword
                    on:input:target=move |ev| {
                        backwards.set(false);
                        keyword.set(ev.target().value());
                    }
                />
            </div>
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=backwards
                    on:change:target=move |ev| backwards.set(ev.target().checked())
                />
                "Use the alphabet backwards instead (Atbash)"
            </label>
            <div class="letter-pairs" role="img" aria-label=label>
                {pairs}
            </div>
            <p class="demo-note">"Top: your letter. Bottom: how it is written."</p>
            <ResultField
                id="substitution-result"
                label="Ciphertext"
                inputs="substitution-message substitution-key"
                value=Signal::derive(move || alphabet.read().encrypt(&message.read()))
            />
        </Panel>
    }
}
