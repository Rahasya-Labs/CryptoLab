use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

use crate::app::page;

use crate::components::{
    decipher::Decipher,
    fingerprint::Fingerprint,
    icon::{Icon, IconView},
    scene::Scene,
    state_figure::StateFigure,
    symbol::{Symbol, SymbolView},
};

/// Sections still to come, in order.
const PLANNED: [(Symbol, &str, &str); 3] = [
    (
        Symbol::Temple,
        "Modern cryptography",
        "AES, SHA-256 and authenticated encryption, step by step.",
    ),
    (
        Symbol::Shankh,
        "Public keys and real systems",
        "Diffie–Hellman, RSA, elliptic curves, and how they protect a web page.",
    ),
    (
        Symbol::Lotus,
        "Post-quantum cryptography",
        "ML-KEM, ML-DSA and SLH-DSA, the NIST standards from 2024.",
    ),
];

#[component]
pub fn HomePage() -> impl IntoView {
    let planned = PLANNED
        .map(|(symbol, title, text)| {
            view! {
                <li>
                    <SymbolView symbol />
                    <div>
                        <h3>{title}</h3>
                        <p>{text}</p>
                    </div>
                </li>
            }
        })
        .collect_view();

    view! {
                <Title text="" />
                <section class="hero">
    <Scene />
                    <div class="container">
                        <div class="hero-text">
                            <h1>
        <Decipher text="Learn. Visualize. Experiment. Understand." />
        </h1>
                            <p class="lead">
                                "CryptoLab opens up cryptographic algorithms so you can see what happens inside them, one step at a time. It is free, open source and runs entirely in your browser."
                            </p>
                            <div class="actions">
                                <A
                                    href=page("/learn/introduction/what-is-cryptography")
                                    attr:class="button button-primary"
                                >
                                    "Start learning"
                                    <IconView icon=Icon::ArrowRight />
                                </A>
                                <A href=page("/learn") attr:class="button">
                                    "See all lessons"
                                </A>
                            </div>
                        </div>
                        <StateFigure />
                        <div class="hero-fingerprint">
                            <Fingerprint text="CryptoLab" />
                            <p class="fingerprint-note">
                                "This pattern is the SHA-256 fingerprint of the word CryptoLab. Every lesson has its own. "
                                <A href=page("/learn/introduction/encoding-encryption-hashing")>
                                    "Learn what a fingerprint is"
                                </A>
                            </p>
                        </div>
                    </div>
                </section>

                <section class="container roadmap" aria-labelledby="roadmap-title">
                    <h2 id="roadmap-title">"From the first secret message to post-quantum"</h2>
                    <p>"CryptoLab is at an early stage. Sections arrive in this order."</p>
                    <ol>
                        <li class="ready">
                            <SymbolView symbol=Symbol::Diya />
                            <div>
                                <h3>
                                    <A href=page("/learn")>"Introduction to cryptography"</A>
                                </h3>
                                <p>
                                    "What it is, where it came from and how the pieces fit together. Eight lessons, ready to read."
                                </p>
                            </div>
                        </li>
                        <li class="ready">
                            <SymbolView symbol=Symbol::Chakra />
                            <div>
                                <h3>
                                    <A href=page("/learn/by-hand/hiding-a-message")>
                                        "Ciphers before computers"
                                    </A>
                                </h3>
                                <p>
                                    "Write in secret by hand, then break a message by counting. Seven lessons, ready to read. More ciphers, up to Enigma, come next."
                                </p>
                            </div>
                        </li>
                        {planned}
                    </ol>
                </section>
            }
}
