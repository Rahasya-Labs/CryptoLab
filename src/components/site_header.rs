use leptos::prelude::*;
use leptos_router::components::A;

use crate::{
    app::page,
    components::{logo::Logo, motion_toggle::MotionToggle, theme_toggle::ThemeToggle},
};

#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        // `rel="external"` keeps the router from treating the jump as a page change.
        <a class="skip-link" href="#main" rel="external">
            "Skip to content"
        </a>
        <header class="site-header">
            <div class="container">
                <A href=page("/") exact=true attr:class="wordmark">
                    <Logo />
                    "CryptoLab"
                </A>
                <nav aria-label="Main">
                    <A href=page("/learn")>"Learn"</A>
                    <A href=page("/algorithms")>"Algorithms"</A>
                    <A href=page("/maths")>"Maths"</A>
                    <A href=page("/aes")>"AES"</A>
                </nav>
                <MotionToggle />
                <ThemeToggle />
            </div>
        </header>
    }
}
