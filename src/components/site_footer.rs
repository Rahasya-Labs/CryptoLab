use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::logo::Logo;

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
                    <A href="/">"Home"</A>
                    <A href="/learn">"Learn"</A>
                    <A href="/aes">"AES"</A>
                    <A href="/design">"Design system"</A>
                </nav>
                <p class="footer-note">
                    "CryptoLab is for learning only. Do not use its code to protect real data. Open source under the MIT licence."
                </p>
            </div>
        </footer>
    }
}
