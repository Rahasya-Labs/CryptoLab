use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;

use crate::lessons::SECTIONS;

#[component]
pub fn LearnPage() -> impl IntoView {
    let sections = SECTIONS
        .iter()
        .map(|section| {
            let lessons = section
                .lessons
                .iter()
                .map(|lesson| {
                    view! {
                        <li>
                            <h3><A href=format!(
                                "/learn/{}/{}",
                                section.slug,
                                lesson.slug,
                            )>{lesson.title}</A></h3>
                            <p>{lesson.summary}</p>
                        </li>
                    }
                })
                .collect_view();
            view! {
                <h2>{section.title}</h2>
                <ol class="lesson-list">{lessons}</ol>
            }
        })
        .collect_view();

    view! {
        <Title text="Learn" />
        <article class="container page">
            <h1>"Learn cryptography"</h1>
            <p>
                "Start at the beginning, or go straight to what you need. No background is assumed."
            </p>
            {sections}
        </article>
    }
}
