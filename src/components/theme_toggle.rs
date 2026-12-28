use leptos::prelude::*;

use crate::{
    components::icon::{Icon, IconView},
    theme::Theme,
};

#[component]
pub fn ThemeToggle() -> impl IntoView {
    let theme = expect_context::<RwSignal<Theme>>();
    let toggle = move |_| {
        let next = theme.get_untracked().toggled();
        next.apply();
        theme.set(next);
    };

    view! {
        <button
            type="button"
            class="icon-button"
            aria-label=move || format!("Switch to {} theme", theme.get().toggled().name())
            on:click=toggle
        >
            {move || match theme.get() {
                Theme::Light => view! { <IconView icon=Icon::Moon /> },
                Theme::Dark => view! { <IconView icon=Icon::Sun /> },
            }}
        </button>
    }
}
