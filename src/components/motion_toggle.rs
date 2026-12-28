use leptos::prelude::*;

use crate::{
    components::icon::{Icon, IconView},
    motion::Motion,
};

/// Stops or starts everything that moves by itself.
#[component]
pub fn MotionToggle() -> impl IntoView {
    let motion = expect_context::<Motion>();
    view! {
        <button
            type="button"
            class="icon-button"
            aria-label=move || {
                if motion.is_on() { "Pause background animation" } else { "Play background animation" }
            }
            on:click=move |_| motion.set(!motion.is_on_untracked())
        >
            {move || {
                let icon = if motion.is_on() { Icon::Pause } else { Icon::Play };
                view! { <IconView icon /> }
            }}
        </button>
    }
}
