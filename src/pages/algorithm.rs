//! The page for one algorithm.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{components::A, hooks::use_params_map};

use crate::{
    app::page,
    components::{
        badge::Badge,
        callout::Callout,
        facts_table::FactsTable,
        letter_pairs::LetterPairs,
        panel::{Panel, RangeField, ResultField, TextField},
    },
    library::{ALGORITHMS, ALPHABET, Algorithm, Key, find},
    pages::not_found::NotFoundPage,
};

#[component]
pub fn AlgorithmPage() -> impl IntoView {
    let params = use_params_map();
    // `/algorithms` has no name in it, and shows the first algorithm.
    move || match params
        .read()
        .get_str("name")
        .map_or(Some(&ALGORITHMS[0]), find)
    {
        Some(algorithm) => view! { <AlgorithmView algorithm /> }.into_any(),
        None => view! { <NotFoundPage /> }.into_any(),
    }
}

#[component]
fn AlgorithmView(algorithm: &'static Algorithm) -> impl IntoView {
    let message = RwSignal::new("Meet me at the ghat".to_string());
    let decrypt = RwSignal::new(false);
    let (key, controls) = match algorithm.key {
        Key::None => (RwSignal::new(0), None),
        Key::Shift { id, start } => {
            let key = RwSignal::new(start);
            let controls = view! {
                <RangeField id label="Key" max=25 value=key />
                <label class="check">
                    <input
                        type="checkbox"
                        prop:checked=decrypt
                        on:change:target=move |ev| decrypt.set(ev.target().checked())
                    />
                    "Decrypt instead"
                </label>
            };
            (key, Some(controls))
        }
    };
    let result = Signal::derive(move || algorithm.run(key.get(), &message.read(), decrypt.get()));
    let written = Signal::derive(move || algorithm.run(key.get(), ALPHABET, false));
    // Without a key, encrypting twice brings the message back, so there is nothing to choose.
    let note = controls
        .is_none()
        .then_some("Run the result through again and your message comes back.");
    let sources = algorithm
        .sources
        .iter()
        .map(|&(title, address)| {
            view! {
                <li>
                    <a href=address>{title}</a>
                </li>
            }
        })
        .collect_view();

    view! {
        <Title text=algorithm.name />
        <article class="lesson">
            <h1>{algorithm.name}</h1>
            <p>
                <Badge status=algorithm.status />
                " "
                {algorithm.summary}
            </p>
            <div class="bench">
            <Panel id="try" title="Try it">
                <TextField id="message" label="Message" value=message />
                {controls}
                <ResultField id="result" label="Result" inputs="message" value=result />
                <LetterPairs written />
                <p class="demo-note">"Top: your letter. Bottom: how it is written."</p>
                <p class="demo-note">{note}</p>
            </Panel>
            <div class="bench-notes">
                <Callout>"This is teaching code. Never use it for real secrets."</Callout>
            <FactsTable algorithms=std::slice::from_ref(algorithm) />
            <p>
                <A href=page(&format!("/learn/{}", algorithm.lesson))>"Read the lesson"</A>
            </p>
            <h2>"Sources"</h2>
            <ul>{sources}</ul>
            </div>
            </div>
        </article>
    }
}
