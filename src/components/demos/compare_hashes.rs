use leptos::prelude::*;

use crate::{
    algorithms::sha256::digest,
    components::{
        fingerprint::{Fingerprint, Squares, changed_squares, difference},
        panel::{Panel, TextField},
    },
};

/// Two messages, their SHA-256 fingerprints, and the squares that differ.
#[component]
pub fn CompareHashesDemo() -> impl IntoView {
    let first = RwSignal::new("Namaste".to_string());
    let second = RwSignal::new("namaste".to_string());
    let digests = Memo::new(move |_| {
        (
            digest(first.read().as_bytes()),
            digest(second.read().as_bytes()),
        )
    });
    let summary = move || match digests.with(|(a, b)| changed_squares(a, b)) {
        0 => "The two messages are the same, so every square matches.".to_string(),
        count => format!("{count} of 256 squares differ."),
    };

    view! {
        <Panel id="compare" title="Try it: change one letter">
            <p class="demo-status">
                "SHA-256 turns any message into 256 bits. Here each filled square is a 1."
            </p>
            <TextField id="compare-first" label="First message" value=first />
            <Fingerprint text=first />
            <TextField id="compare-second" label="Second message" value=second />
            <Fingerprint text=second />
            <p class="demo-label" id="compare-result">
                "Squares that differ"
            </p>
            <div class="squares-changed">
                <Squares digest=Signal::derive(move || digests.with(|(a, b)| difference(a, b))) />
            </div>
            <output for="compare-first compare-second" aria-labelledby="compare-result">
                {summary}
            </output>
        </Panel>
    }
}
