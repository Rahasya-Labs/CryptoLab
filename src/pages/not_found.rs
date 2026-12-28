use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

#[component]
pub fn NotFoundPage() -> impl IntoView {
    view! {
        <Title text="Page not found" />
        <article class="container page">
            <h1>"Page not found"</h1>
            <p>"Nothing exists at this address. Check the link, or go back to the start."</p>
            <A href="/" attr:class="button button-primary">
                "Go to the homepage"
            </A>
        </article>
    }
}
