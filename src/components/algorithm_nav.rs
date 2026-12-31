//! The panel that lists every algorithm, or every topic in mathematics: beside the page on a wide screen, and over it,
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

/// `shown` is the slug on the screen, or `compare`. `maths` lists the mathematics
/// instead of the algorithms.
#[component]
pub fn AlgorithmNav(
    #[prop(into)] shown: Signal<String>,
    #[prop(optional)] maths: bool,
) -> impl IntoView {
    let (title, find, all) = if maths {
        ("Mathematics", "Find a topic", "All topics")
    } else {
        ("Algorithms", "Find an algorithm", "All algorithms")
    };
    let query = RwSignal::new(String::new());
    let current = move |slug: &'static str| move || (shown.get() == slug).then_some("page");
    let topics = move || {
        concepts(&query.read())
            .into_iter()
            .map(|concept| {
                view! {
                    <li>
                        <a
                            href=page(&format!("/maths/{}", concept.slug))
                            aria-current=current(concept.slug)
                            on:click=move |_| close()
                        >
                            <span>{concept.name}</span>
                        </a>
                    </li>
                }
            })
            .collect_view()
    };
    let ciphers = move || {
        families(&query.read())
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
            .collect_view()
    };
    let nothing = move || {
        if maths {
            concepts(&query.read()).is_empty()
        } else {
            families(&query.read()).is_empty()
        }
    };
    let list = move || {
        if nothing() {
            view! { <p class="nav-none">"Nothing by that name."</p> }.into_any()
        } else if maths {
            view! { <ul>{topics}</ul> }.into_any()
        } else {
            ciphers().into_any()
        }
    };
    let compare = (!maths).then(|| {
        view! {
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
        }
    });
    view! {
        <button type="button" class="button algorithm-open" popovertarget=ID>
            {all}
        </button>
        <nav class="algorithm-nav" id=ID popover="auto" aria-label=title>
            <button type="button" class="button algorithm-close" popovertarget=ID popovertargetaction="hide">
                "Close"
            </button>
            <input
                type="search"
                placeholder=find
                aria-label=find
                autocomplete="off"
                prop:value=query
                on:input:target=move |ev| query.set(ev.target().value())
            />
            <div class="nav-list">{list}</div>
            {compare}
        </nav>
    }
}
