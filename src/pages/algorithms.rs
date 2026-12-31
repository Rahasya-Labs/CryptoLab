//! The list of algorithms.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

use crate::{app::page, components::badge::Badge, library::ALGORITHMS};

#[component]
pub fn AlgorithmsPage() -> impl IntoView {
    let algorithms = ALGORITHMS
        .iter()
        .map(|algorithm| {
            view! {
                <li>
                    <h3>
                        <A href=page(&format!("/algorithms/{}", algorithm.slug))>{algorithm.name}</A>
                    </h3>
                    <p>
                        <Badge status=algorithm.status />
                        " "
                        {algorithm.summary}
                    </p>
                </li>
            }
        })
        .collect_view();

    view! {
        <Title text="Algorithms" />
        <article class="container page">
            <h1>"Algorithms"</h1>
            <p>"Pick one and try it with your own words."</p>
            <h2>"Ciphers"</h2>
            <ul class="lesson-list unnumbered">{algorithms}</ul>
            <p>
                <A href=page("/algorithms/compare")>"Compare them side by side"</A>
            </p>
        </article>
    }
}
