//! One message, run through every algorithm.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

use crate::{
    app::page,
    components::{
        callout::Callout,
        facts_table::FactsTable,
        panel::{Panel, RangeField, ResultField, TextField},
    },
    library::{ALGORITHMS, Key},
};

/// Every algorithm listed is a text cipher. When another kind arrives, group them here:
/// a cipher is never compared with a hash.
#[component]
pub fn ComparePage() -> impl IntoView {
    let message = RwSignal::new("Meet me at the ghat".to_string());
    let results = ALGORITHMS
        .iter()
        .map(|algorithm| {
            let (key, slider) = match algorithm.key {
                Key::None => (RwSignal::new(0), None),
                Key::Shift { id, start } => {
                    let key = RwSignal::new(start);
                    let label = format!("{} key", algorithm.name);
                    (
                        key,
                        Some(view! { <RangeField id label max=25 value=key /> }),
                    )
                }
            };
            view! {
                {slider}
                <ResultField
                    id=algorithm.slug
                    label=algorithm.name
                    inputs="message"
                    value=Signal::derive(move || algorithm.run(key.get(), &message.read(), false))
                />
            }
        })
        .collect_view();

    view! {
        <Title text="Compare algorithms" />
        <article class="container page">
            <h1>"Compare algorithms"</h1>
            <p>"Type one message and see what each cipher makes of it."</p>
            <div class="bench">
            <Panel id="compare" title="Try it">
                <TextField id="message" label="Message" value=message />
                {results}
            </Panel>
            <div class="bench-notes">
                <Callout>"This is teaching code. Never use it for real secrets."</Callout>
            <FactsTable algorithms=&ALGORITHMS />
            <p>
                <A href=page("/algorithms")>"All algorithms"</A>
            </p>
            </div>
            </div>
        </article>
    }
}
