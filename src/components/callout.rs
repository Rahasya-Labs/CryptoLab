use leptos::prelude::*;

use crate::components::icon::{Icon, IconView};

/// A short message the reader should not miss.
#[component]
pub fn Callout(children: Children) -> impl IntoView {
    view! {
        <div class="callout">
            <IconView icon=Icon::Warning />
            <p>{children()}</p>
        </div>
    }
}
