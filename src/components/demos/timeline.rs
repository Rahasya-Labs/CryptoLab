use leptos::prelude::*;

use crate::{
    components::badge::{Badge, Status},
    lessons::history::Event,
};

#[component]
pub fn Timeline(events: &'static [Event]) -> impl IntoView {
    let items = events
        .iter()
        .map(|event| {
            view! {
                <li>
                    <p class="event-date">
                        {event.date}
                        {event.debated.then(|| view! { <Badge status=Status::Debated /> })}
                    </p>
                    <h3>{event.title}</h3>
                    <p>{event.text}</p>
                    <p class="event-source">
                        "Source: " <a href=event.source_url>{event.source_name}</a>
                    </p>
                </li>
            }
        })
        .collect_view();

    view! { <ol class="timeline">{items}</ol> }
}
