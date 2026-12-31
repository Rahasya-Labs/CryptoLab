//! The page for one idea from mathematics.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::hooks::use_params_map;

use crate::{
    components::demos::DemoView,
    lessons::body::{Block, parse_body},
    library::{Concept, find_concept},
    pages::not_found::NotFoundPage,
};

#[component]
pub fn ConceptPage() -> impl IntoView {
    let params = use_params_map();
    move || match find_concept(params.read().get_str("concept").unwrap_or_default()) {
        Some(concept) => view! { <ConceptView concept /> }.into_any(),
        None => view! { <NotFoundPage /> }.into_any(),
    }
}

#[component]
fn ConceptView(concept: &'static Concept) -> impl IntoView {
    let blocks = parse_body(concept.body)
        .expect("tests check that every concept page parses")
        .into_iter()
        .map(|block| match block {
            Block::Html(html) => {
                view! { <div class="lesson-text" inner_html=html></div> }.into_any()
            }
            Block::Demo(demo) => view! { <DemoView demo /> }.into_any(),
        })
        .collect_view();
    view! {
        <Title text=concept.name />
        <article class="lesson">
            <h1>{concept.name}</h1>
            {blocks}
        </article>
    }
}
