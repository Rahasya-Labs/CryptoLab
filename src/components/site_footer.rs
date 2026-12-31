use leptos::prelude::*;
use leptos_router::components::A;

use crate::{app::page, components::logo::Logo};

#[component]
pub fn SiteFooter() -> impl IntoView {
    view! {
        <footer class="site-footer">
            <div class="container">
                <div>
                    <p class="wordmark">
                        <Logo />
                        "CryptoLab"
                    </p>
                    <p lang="hi-Latn">
                        "Cryptography ko samjho. Apni bhasha mein. Apne examples ke saath."
                    </p>
                </div>
                <nav aria-label="Footer">
                    <A href=page("/")>"Home"</A>
                    <A href=page("/learn")>"Learn"</A>
                    <A href=page("/algorithms")>"Algorithms"</A>
                    <A href=page("/maths")>"Maths"</A>
                    <A href=page("/aes")>"AES"</A>
                    <A href=page("/design")>"Design system"</A>
                </nav>
                <p class="footer-note">
                    "CryptoLab is for learning only. Do not use its code to protect real data. Open source under the MIT licence."
                </p>
            </div>
        </footer>
    }
}
