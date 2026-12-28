use leptos::prelude::*;

/// The sky, a turning lotus mandala and a line of temples with lit diyas.
/// Fills the nearest positioned parent. The drawings are in `assets/art/`.
#[component]
pub fn Scene() -> impl IntoView {
    const ART: &str = concat!(
        include_str!("../../assets/art/sky.svg"),
        include_str!("../../assets/art/mandala.svg"),
        include_str!("../../assets/art/temples.svg"),
    );
    view! { <div class="scene" aria-hidden="true" inner_html=ART></div> }
}
