//! The facts about one algorithm, or several side by side.

use leptos::prelude::*;

use crate::{components::badge::Badge, library::Algorithm};

/// One column for each algorithm. The table scrolls sideways on a narrow screen.
#[component]
pub fn FactsTable(algorithms: &'static [Algorithm]) -> impl IntoView {
    let row = move |title: &'static str, fact: fn(&'static Algorithm) -> AnyView| {
        view! {
            <tr>
                <th scope="row">{title}</th>
                {algorithms.iter().map(|a| view! { <td>{fact(a)}</td> }).collect_view()}
            </tr>
        }
    };
    view! {
        <div class="facts-scroll" tabindex="0" role="region" aria-label="Facts">
            <table class="facts">
                <caption>"Facts"</caption>
                <thead>
                    <tr>
                        <td></td>
                        {algorithms
                            .iter()
                            .map(|a| view! { <th scope="col">{a.name}</th> })
                            .collect_view()}
                    </tr>
                </thead>
                <tbody>
                    {row("Kind", |a| a.kind.into_any())}
                    {row("To encrypt", |a| a.encrypts.into_any())}
                    {row("To decrypt", |a| a.decrypts.into_any())}
                    {row("Possible keys", |a| a.possible_keys.into_any())}
                    {row("Status", |a| view! { <Badge status=a.status /> }.into_any())}
                    {row("How it breaks", |a| a.breaks.into_any())}
                </tbody>
            </table>
            <p class="demo-note">
                "x is the number of the plain letter and y of the secret letter, from A = 0 to Z = 25."
            </p>
        </div>
    }
}
