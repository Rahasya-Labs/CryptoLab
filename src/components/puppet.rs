use leptos::prelude::*;

/// Hanuman as a leather shadow puppet, after the tholu bommalata of Andhra Pradesh.
/// He flies when `there` changes, and his joints move only while he flies.
/// The drawing is in `assets/art/`. Its colours stay the same in both themes.
#[component]
pub fn Puppet(#[prop(into)] there: Signal<bool>) -> impl IntoView {
    const ART: &str = include_str!("../../assets/art/hanuman.svg");
    let flying = RwSignal::new(false);
    Effect::new(move |before: Option<bool>| {
        let now = there.get();
        if before.is_some_and(|before| before != now) {
            flying.set(true);
        }
        now
    });

    view! {
        <div
            class="puppet"
            class:there=there
            class:flying=flying
            role="img"
            aria-label="A shadow puppet of Hanuman above the sea, holding out Rama’s ring"
            on:transitionend=move |_| flying.set(false)
            inner_html=ART
        ></div>
    }
}
