use leptos::prelude::*;

/// The mark: blocks forming a C around one protected block.
/// Keep in step with `assets/favicon.svg`.
#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <svg class="logo" viewBox="0 0 28 28" aria-hidden="true">
            // In the order that they light up under the pointer.
            <path class="logo-wall" d="M20 0h8v8h-8z" />
            <path class="logo-wall" d="M10 0h8v8h-8z" />
            <path class="logo-wall" d="M0 0h8v8h-8z" />
            <path class="logo-wall" d="M0 10h8v8h-8z" />
            <path class="logo-wall" d="M0 20h8v8h-8z" />
            <path class="logo-wall" d="M10 20h8v8h-8z" />
            <path class="logo-wall" d="M20 20h8v8h-8z" />
            <path class="logo-core" d="M10 10h8v8h-8z" />
        </svg>
    }
}
