use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::{logo::Logo, motion_toggle::MotionToggle, theme_toggle::ThemeToggle};

#[component]
pub fn SiteHeader() -> impl IntoView {
    view! {
        // `rel="external"` keeps the router from treating the jump as a page change.
        <a class="skip-link" href="#main" rel="external">
            "Skip to content"
        </a>
        <header class="site-header">
            <div class="container">
                <A href="/" exact=true attr:class="wordmark">
                    <Logo />
                    "CryptoLab"
                </A>
                <nav aria-label="Main">
                    <A href="/learn">"Learn"</A>
                    <A href="/aes">"AES"</A>
                </nav>
                <MotionToggle />
                <ThemeToggle />
            </div>
        </header>
    }
}
