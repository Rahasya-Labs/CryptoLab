use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::{
    components::{ParentRoute, Route, Router, Routes},
    path,
};

use crate::{
    components::{kolam::KolamField, site_footer::SiteFooter, site_header::SiteHeader},
    motion::Motion,
    pages::{
        aes::AesPage, algorithm::AlgorithmPage, algorithms::AlgorithmsPage, compare::ComparePage,
        concept::ConceptPage, design::DesignPage, home::HomePage, learn::LearnPage,
        lesson::LessonPage, maths::MathsPage, not_found::NotFoundPage,
    },
    theme::Theme,
};

/// The folder that the site is served from, such as `/CryptoLab`. Empty at the root of a host.
/// Set `SITE_BASE` when building.
pub const BASE: &str = match option_env!("SITE_BASE") {
    Some(base) => base,
    None => "",
};

/// The address of a page, for links. The router leaves addresses that begin with `/` as they are.
pub fn page(path: &str) -> String {
    format!("{BASE}{path}")
}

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
        <Router base=BASE>
            <SiteHeader />
            <main id="main" tabindex="-1">
                <Routes fallback=NotFoundPage>
                    <Route path=path!("/") view=HomePage />
                    <Route path=path!("/learn") view=LearnPage />
                    <Route path=path!("/learn/:section/:lesson") view=LessonPage />
                    <ParentRoute path=path!("/algorithms") view=AlgorithmsPage>
                        <Route path=path!("") view=AlgorithmPage />
                        <Route path=path!("compare") view=ComparePage />
                        <Route path=path!(":name") view=AlgorithmPage />
                    </ParentRoute>
                    <ParentRoute path=path!("/maths") view=MathsPage>
                        <Route path=path!("") view=ConceptPage />
                        <Route path=path!(":concept") view=ConceptPage />
                    </ParentRoute>
                    <Route path=path!("/aes") view=AesPage />
                    <Route path=path!("/design") view=DesignPage />
                </Routes>
            </main>
            <SiteFooter />
        </Router>
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    #[test]
    fn links_use_the_base_of_the_site() {
        for folder in ["src/pages", "src/components"] {
            for file in fs::read_dir(folder).unwrap() {
                let path = file.unwrap().path();
                if path.is_file() {
                    let source = fs::read_to_string(&path).unwrap();
                    assert!(
                        !source.contains("href=\"/"),
                        "{}: write href=page(\"/...\")",
                        path.display()
                    );
                }
            }
        }
    }
}
