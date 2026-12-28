use leptos::prelude::*;

use crate::components::icon::{Icon, IconView};

pub struct Choice {
    pub text: &'static str,
    pub correct: bool,
    /// Explains why the choice is right or wrong. Shown after checking.
    pub why: &'static str,
}

/// One question with one right answer. Nothing is scored or stored.
#[component]
pub fn Quiz(id: &'static str, question: &'static str, choices: &'static [Choice]) -> impl IntoView {
    let picked = RwSignal::new(None::<usize>);
    let checked = RwSignal::new(false);

    let options = choices
        .iter()
        .enumerate()
        .map(|(index, choice)| {
            view! {
                <label>
                    <input
                        type="radio"
                        name=id
                        on:change=move |_| {
                            picked.set(Some(index));
                            checked.set(false);
                        }
                    />
                    <span>{choice.text}</span>
                </label>
            }
        })
        .collect_view();
    let feedback = move || {
        checked
            .get()
            .then(|| match picked.get().map(|index| &choices[index]) {
                Some(choice) => {
                    let (icon, class, verdict) = if choice.correct {
                        (Icon::Check, "quiz-right", "Correct. ")
                    } else {
                        (Icon::Cross, "quiz-wrong", "Not this one. ")
                    };
                    let petals = choice.correct.then(|| {
                        (0..18)
                            .map(|petal| view! { <i style=format!("--petal: {petal}")></i> })
                            .collect_view()
                    });
                    view! {
                    <span class="petals" aria-hidden="true">{petals}</span>
                    <p class=class>
                            <IconView icon />
                            <span>
                                <strong>{verdict}</strong>
                                {choice.why}
                            </span>
                        </p>
                    }
                    .into_any()
                }
                None => view! { <p>"Choose an answer first."</p> }.into_any(),
            })
    };

    view! {
        <form
            class="quiz"
            on:submit=move |ev| {
                ev.prevent_default();
                checked.set(true);
            }
        >
            <fieldset>
                <legend>{question}</legend>
                {options}
            </fieldset>
            <button type="submit" class="button">
                "Check answer"
            </button>
            <div class="quiz-feedback" aria-live="polite">
                {feedback}
            </div>
        </form>
    }
}
