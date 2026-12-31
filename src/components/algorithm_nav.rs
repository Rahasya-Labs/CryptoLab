//! The panel that lists every algorithm: beside the page on a wide screen, and over it,
//! opened by a button, on a narrow one.

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::{
    app::page,
    components::{
        badge::Status,
        icon::{Icon, IconView},
    },
    library::{concepts, families},
};

const ID: &str = "algorithm-list";

/// On a narrow screen, choosing a page puts the panel away.
fn close() {
    let panel = document()
        .get_element_by_id(ID)
        .and_then(|element| element.dyn_into::<web_sys::HtmlElement>().ok());
    if let Some(panel) = panel {
        // It fails only when the panel is not open, which is the case on a wide screen.
        let _ = panel.hide_popover();
    }
}

/// `shown` is the slug on the screen, or `compare`.
#[component]
pub fn AlgorithmNav(#[prop(into)] shown: Signal<String>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let current = move |slug: &'static str| move || (shown.get() == slug).then_some("page");
    let list = move || {
        let found = families(&query.read());
        let maths = concepts(&query.read());
        if found.is_empty() && maths.is_empty() {
            return view! { <p class="nav-none">"Nothing by that name."</p> }.into_any();
        }
        let maths = (!maths.is_empty()).then(|| {
            let links = maths
                .into_iter()
                .map(|concept| {
                    view! {
                        <li>
                            <a
                                href=page(&format!("/algorithms/maths/{}", concept.slug))
                                aria-current=current(concept.slug)
                                on:click=move |_| close()
                            >
                                <span>{concept.name}</span>
                            </a>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <p>"Mathematics"</p>
                <ul>{links}</ul>
            }
        });
        let ciphers = found
            .into_iter()
            .map(|(family, algorithms)| {
                let links = algorithms
                    .into_iter()
                    .map(|algorithm| {
                        let status = algorithm.status;
                        let broken = matches!(status, Status::Broken);
                        view! {
                            <li>
                                <a
                                    href=page(&format!("/algorithms/{}", algorithm.slug))
                                    aria-current=current(algorithm.slug)
                                    on:click=move |_| close()
                                >
                                    <span>
                                        {algorithm.name}
                                        <small class:nav-broken=broken>
                                            {broken.then(|| view! { <IconView icon=Icon::Warning /> })}
                                            {status.label()}
                                        </small>
                                    </span>
                                </a>
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <p>{family}</p>
                    <ul>{links}</ul>
                }
            })
            .collect_view();
        view! {
            {ciphers}
            {maths}
        }
        .into_any()
    };
    view! {
        <button type="button" class="button algorithm-open" popovertarget=ID>
            "All algorithms"
        </button>
        <nav class="algorithm-nav" id=ID popover="auto" aria-label="Algorithms">
            <button type="button" class="button algorithm-close" popovertarget=ID popovertargetaction="hide">
                "Close"
            </button>
            <input
                type="search"
                placeholder="Find an algorithm"
                aria-label="Find an algorithm"
                autocomplete="off"
                prop:value=query
                on:input:target=move |ev| query.set(ev.target().value())
            />
            <div class="nav-list">{list}</div>
            <ul class="nav-compare">
                <li>
                    <a
                        href=page("/algorithms/compare")
                        aria-current=current("compare")
                        on:click=move |_| close()
                    >
                        <span>"Compare them"</span>
                    </a>
                </li>
            </ul>
        </nav>
    }
}
