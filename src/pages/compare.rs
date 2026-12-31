//! One message, run through every algorithm.

use leptos::prelude::*;
use leptos_meta::Title;

use crate::{
    components::{
        callout::Callout,
        facts_table::FactsTable,
        key_fields::KeyFields,
        panel::{Panel, ResultField, TextField},
    },
    library::ALGORITHMS,
};

/// Every algorithm listed is a text cipher. When another kind arrives, group them here:
/// a cipher is never compared with a hash.
#[component]
pub fn ComparePage() -> impl IntoView {
    let message = RwSignal::new("Meet me at the ghat".to_string());
    let results = ALGORITHMS
        .iter()
        .map(|algorithm| {
            let key: Vec<RwSignal<u8>> = algorithm
                .starting_key()
                .into_iter()
                .map(RwSignal::new)
                .collect();
            let numbers = key.clone();
            let result = Signal::derive(move || {
                let numbers: Vec<u8> = numbers.iter().map(|number| number.get()).collect();
                algorithm.run(&numbers, &message.read(), false)
            });
            view! {
                <KeyFields algorithm key named=true />
                <ResultField
                    id=algorithm.slug
                    label=algorithm.name
                    inputs="message"
                    value=result
                />
            }
        })
        .collect_view();

    view! {
        <Title text="Compare algorithms" />
        <article class="lesson">
            <h1>"Compare algorithms"</h1>
            <p>"Type one message and see what each cipher makes of it."</p>
            // Stacked, because the facts table gains a column with every cipher.
            <Callout>"This is teaching code. Never use it for real secrets."</Callout>
            <Panel id="compare" title="Try it">
                <TextField id="message" label="Message" value=message />
                {results}
            </Panel>
            <FactsTable algorithms=&ALGORITHMS />
        </article>
    }
}
