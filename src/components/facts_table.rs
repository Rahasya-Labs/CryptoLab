//! The facts about one algorithm, or several side by side.

use leptos::prelude::*;

use crate::{components::badge::Badge, library::Algorithm};

type Fact = (&'static str, fn(&'static Algorithm) -> AnyView);

const FACTS: [Fact; 6] = [
    ("Kind", |a| a.kind.into_any()),
    ("To encrypt", |a| a.encrypts.into_any()),
    ("To decrypt", |a| a.decrypts.into_any()),
    ("Possible keys", |a| a.possible_keys.into_any()),
    ("Status", |a| view! { <Badge status=a.status /> }.into_any()),
    ("How it breaks", |a| a.breaks.into_any()),
];

/// One row for each fact about a single algorithm. Several algorithms get a row each
/// instead, so that the list can grow. The table scrolls sideways on a narrow screen.
#[component]
pub fn FactsTable(algorithms: &'static [Algorithm]) -> impl IntoView {
    let one = algorithms.len() == 1;
    let heads = FACTS
        .iter()
        .map(|(title, _)| view! { <th scope="col">{*title}</th> })
        .collect_view();
    let head = (!one).then(|| {
        view! {
            <thead>
                <tr>
                    <th scope="col">"Name"</th>
                    {heads}
                </tr>
            </thead>
        }
    });
    let rows = if one {
        FACTS
            .iter()
            .map(|(title, fact)| {
                view! {
                    <tr>
                        <th scope="row">{*title}</th>
                        <td>{fact(&algorithms[0])}</td>
                    </tr>
                }
                .into_any()
            })
            .collect_view()
    } else {
        algorithms
            .iter()
            .map(|algorithm| {
                let facts = FACTS
                    .iter()
                    .map(|(_, fact)| view! { <td>{fact(algorithm)}</td> })
                    .collect_view();
                view! {
                    <tr>
                        <th scope="row">{algorithm.name}</th>
                        {facts}
                    </tr>
                }
                .into_any()
            })
            .collect_view()
    };
    // Only ciphers that do sums have an x in them.
    let note = algorithms.iter().any(|a| a.encrypts.contains('x')).then(|| {
        view! {
            <p class="demo-note">
                "x is the number of the plain letter and y of the secret letter, from A = 0 to Z = 25."
            </p>
        }
    });
    view! {
        <div class="facts-scroll" tabindex="0" role="region" aria-label="Facts">
            <table class="facts" class:facts-many=!one>
                <caption>"Facts"</caption>
                {head}
                <tbody>{rows}</tbody>
            </table>
        </div>
        {note}
    }
}
