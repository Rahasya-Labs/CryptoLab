//! The frame around the algorithm pages: the list on one side, the chosen one beside it.

use leptos::prelude::*;
use leptos_router::{components::Outlet, hooks::use_location};

use crate::{components::algorithm_nav::AlgorithmNav, library::shown};

#[component]
pub fn AlgorithmsPage() -> impl IntoView {
    let pathname = use_location().pathname;
    let shown = Signal::derive(move || shown(&pathname.read()).to_string());
    view! {
        <div class="container lesson-layout algorithm-layout">
            <AlgorithmNav shown />
            <Outlet />
        </div>
    }
}
