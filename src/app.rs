use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::{
    components::{Route, Router, Routes},
    path,
};

use crate::{
    components::{kolam::KolamField, site_footer::SiteFooter, site_header::SiteHeader},
    motion::Motion,
    pages::{
        aes::AesPage, design::DesignPage, home::HomePage, learn::LearnPage, lesson::LessonPage,
        not_found::NotFoundPage,
    },
    theme::Theme,
};

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    // Shared, so that every theme button shows the same state.
    provide_context(RwSignal::new(Theme::current()));
    provide_context(Motion::load());

    view! {
        <Title formatter=|page: String| {
            if page.is_empty() { "CryptoLab".to_string() } else { format!("{page} | CryptoLab") }
        } />
        <KolamField />
        <Router>
            <SiteHeader />
            <main id="main" tabindex="-1">
                <Routes fallback=NotFoundPage>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/learn") view=LearnPage />
                    <Route path=path!("/learn/:section/:lesson") view=LessonPage />
                    <Route path=path!("/aes") view=AesPage />
                    <Route path=path!("/design") view=DesignPage />
                </Routes>
            </main>
            <SiteFooter />
        </Router>
    }
}
