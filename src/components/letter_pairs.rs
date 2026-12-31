//! The alphabet, with what each letter is written as underneath.

use leptos::prelude::*;

/// `written` holds the 26 letters that `A` to `Z` become.
#[component]
pub fn LetterPairs(#[prop(into)] written: Signal<String>) -> impl IntoView {
    let pairs = (0..26_usize)
        .map(|place| {
            view! {
                <span class="letter-pair">
                    <span>{char::from(b'A' + place as u8)}</span>
                    <strong>{move || written.read().chars().nth(place)}</strong>
                </span>
            }
        })
        .collect_view();
    let label = move || {
        let letters: Vec<String> = written.read().chars().map(String::from).collect();
        format!("The letters A to Z are written as {}", letters.join(" "))
    };
    view! {
        <div class="letter-pairs" role="img" aria-label=label>
            {pairs}
        </div>
    }
}
