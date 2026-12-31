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
        key_fields::KeyFields,
        letter_pairs::LetterPairs,
        panel::{Panel, ResultField, TextField},
    },
    library::{ALGORITHMS, ALPHABET, Algorithm, find, find_concept},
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
    let key: Vec<RwSignal<u8>> = algorithm
        .starting_key()
        .into_iter()
        .map(RwSignal::new)
        .collect();
    let numbers = {
        let key = key.clone();
        Signal::derive(move || key.iter().map(|number| number.get()).collect::<Vec<u8>>())
    };
    let controls = (!algorithm.keys.is_empty()).then(|| {
        view! {
            <KeyFields algorithm key />
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=decrypt
                    on:change:target=move |ev| decrypt.set(ev.target().checked())
                />
                "Decrypt instead"
            </label>
        }
    });
    let result =
        Signal::derive(move || algorithm.run(&numbers.read(), &message.read(), decrypt.get()));
    let written = Signal::derive(move || algorithm.run(&numbers.read(), ALPHABET, false));
    let working = move || algorithm.working(&numbers.read(), &message.read(), decrypt.get());
    // Without a key, encrypting twice brings the message back, so there is nothing to choose.
    let note = controls
        .is_none()
        .then_some("Run the result through again and your message comes back.");
    let maths = algorithm
        .maths
        .iter()
        .filter_map(|slug| find_concept(slug))
        .map(|concept| {
            view! {
                <li>
                    <A href=page(&format!("/maths/{}", concept.slug))>{concept.name}</A>
                </li>
            }
        })
        .collect_view();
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
                <h3>"The first letter, worked out"</h3>
                <p class="maths-words">
                    {move || working().unwrap_or_else(|| "Type a letter from A to Z to see its sum.".to_string())}
                </p>
            </Panel>
            <div class="bench-notes">
                <Callout>"This is teaching code. Never use it for real secrets."</Callout>
            <h2>"How it works"</h2>
            <p>{algorithm.how}</p>
            <FactsTable algorithms=std::slice::from_ref(algorithm) />
            <p>
                <A href=page(&format!("/learn/{}", algorithm.lesson))>"Read the lesson on replacing letters"</A>
            </p>
            <h2>"The mathematics"</h2>
            <ul>{maths}</ul>
            <h2>"Sources"</h2>
            <ul>{sources}</ul>
            </div>
            </div>
        </article>
    }
}
