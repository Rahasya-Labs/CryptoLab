use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{components::A, hooks::use_params_map};

use crate::{
    app::page,
    components::{
        decipher::Decipher,
        demos::DemoView,
        fingerprint::Fingerprint,
        icon::{Icon, IconView},
        reading_progress::ReadingProgress,
    },
    lessons::{
        Section,
        body::{Block, headings, parse_body},
        find,
    },
    pages::not_found::NotFoundPage,
};

#[component]
pub fn LessonPage() -> impl IntoView {
    let params = use_params_map();
    // Moving between lessons swaps the content in place, so point keyboard and
    // screen-reader users at the new title. A first visit keeps the normal focus.
    let visited = StoredValue::new(false);

    move || {
        let params = params.read();
        let section = params.get_str("section").unwrap_or_default();
        let lesson = params.get_str("lesson").unwrap_or_default();
        match find(section, lesson) {
            Some((section, index)) => {
                let focus_title = visited.get_value();
                visited.set_value(true);
                view! { <LessonView section index focus_title /> }.into_any()
            }
            None => view! { <NotFoundPage /> }.into_any(),
        }
    }
}

/// Goes to the part that the address names. Such a link arrives before the text is on the page.
pub fn scroll_to_part() {
    let hash = window().location().hash().unwrap_or_default();
    let part = hash.strip_prefix('#').filter(|id| !id.is_empty());
    if let Some(part) = part.and_then(|id| document().get_element_by_id(id)) {
        part.scroll_into_view();
    }
}

#[component]
fn LessonView(section: &'static Section, index: usize, focus_title: bool) -> impl IntoView {
    let lesson = &section.lessons[index];
    let title = NodeRef::<leptos::html::H1>::new();
    Effect::new(move |_| {
        if let Some(title) = title.get().filter(|_| focus_title) {
            let _ = title.focus();
        }
    });
    Effect::new(|_| scroll_to_part());
    let blocks = parse_body(lesson.body)
        .expect("tests check that every lesson parses")
        .into_iter()
        .map(|block| match block {
            Block::Html(html) => {
                view! { <div class="lesson-text" inner_html=html></div> }.into_any()
            }
            Block::Demo(demo) => view! { <DemoView demo /> }.into_any(),
        })
        .collect_view();
    let link = |index: usize, class: &'static str| {
        section.lessons.get(index).map(|lesson| {
            view! {
                <A href=address(section, index) attr:class=class>
                    <span>{if class == "next" { "Next" } else { "Previous" }}</span>
                    <strong>{lesson.title}</strong>
                    <IconView icon=if class == "next" { Icon::ArrowRight } else { Icon::ArrowLeft } />
                </A>
            }
        })
    };
    let outline = section
        .lessons
        .iter()
        .enumerate()
        .map(|(index, lesson)| {
            view! {
                <li>
                    <A href=address(section, index)>{lesson.title}</A>
                </li>
            }
        })
        .collect_view();

    let contents = headings(lesson.body)
        .into_iter()
        .map(|(id, title)| {
            view! {
                <li>
                    <a href=format!("#{id}")>{title}</a>
                </li>
            }
        })
        .collect_view();

    view! {
        <Title text=lesson.title />
        <ReadingProgress />
        <div class="container lesson-layout with-contents">
            <nav class="outline" aria-label=section.title>
                <p>{section.title}</p>
                <ol>{outline}</ol>
            </nav>
            <article class="lesson">
                <header>
                    <h1 node_ref=title tabindex="-1">
                        <Decipher text=lesson.title />
                    </h1>
                    <p class="lesson-section">
                        {format!(
                            "{}, lesson {} of {}",
                            section.title,
                            index + 1,
                            section.lessons.len(),
                        )}
                    </p>
                    <Fingerprint text=lesson.title />
                </header>
                {blocks}
                <nav class="lesson-nav" aria-label="Lessons">
                    {index.checked_sub(1).and_then(|previous| link(previous, "previous"))}
                    {link(index + 1, "next")}
                </nav>
            </article>
            <nav class="outline contents" aria-label="On this page">
                <p>"On this page"</p>
                <ol>{contents}</ol>
            </nav>
        </div>
    }
}

fn address(section: &Section, index: usize) -> String {
    page(&format!(
        "/learn/{}/{}",
        section.slug, section.lessons[index].slug
    ))
}
