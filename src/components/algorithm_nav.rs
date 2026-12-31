//! The sidebar that lists every algorithm.

use leptos::prelude::*;

use crate::{app::page, library::ALGORITHMS};

/// `shown` is the slug on the screen, or `compare`.
#[component]
pub fn AlgorithmNav(#[prop(into)] shown: Signal<String>) -> impl IntoView {
    let link = move |slug: &'static str, name: &'static str| {
        view! {
            <li>
                <a
                    href=page(&format!("/algorithms/{slug}"))
                    aria-current=move || (shown.get() == slug).then_some("page")
                >
                    {name}
                </a>
            </li>
        }
    };
    let ciphers = ALGORITHMS
        .iter()
        .map(|algorithm| link(algorithm.slug, algorithm.name))
        .collect_view();
    view! {
        <nav class="outline algorithm-nav" aria-label="Algorithms">
            <p>"Ciphers"</p>
            <ol>{ciphers}</ol>
            <ol>{link("compare", "Compare them")}</ol>
        </nav>
    }
}
