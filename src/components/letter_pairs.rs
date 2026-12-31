//! Letters, with what each is written as underneath.

use leptos::prelude::*;

/// `written` holds the 26 letters that `A` to `Z` become.
#[component]
pub fn LetterPairs(#[prop(into)] written: Signal<String>) -> impl IntoView {
    let pairs = (0..26_usize)
        .map(|place| {
            view! {
                <span class="letter-pair">
                    <span>{char::from(b'A' + place as u8)}</span>
                    <strong>{move || written.read().chars().nth(place)}</strong>
                </span>
            }
        })
        .collect_view();
    let label = move || {
        let letters: Vec<String> = written.read().chars().map(String::from).collect();
        format!("The letters A to Z are written as {}", letters.join(" "))
    };
    view! {
        <div class="letter-pairs" role="img" aria-label=label>
            {pairs}
        </div>
    }
}

/// The most letters shown. A multiple of the row, so that pairs never break.
const SHOWN: usize = 24;

/// The start of a message. Each stack is read from top to bottom: the letter, then the key
/// letter if there is one, then the result. `twos` keeps pairs of letters together.
#[component]
pub fn LetterStacks(
    #[prop(into)] stacks: Signal<Vec<String>>,
    #[prop(optional)] twos: bool,
) -> impl IntoView {
    let shown = move || {
        stacks
            .get()
            .into_iter()
            .take(SHOWN)
            .map(|stack| {
                let last = stack.chars().count() - 1;
                let letters = stack
                    .chars()
                    .enumerate()
                    .map(|(place, letter)| {
                        if place == last {
                            view! { <strong>{letter}</strong> }.into_any()
                        } else {
                            view! { <span>{letter}</span> }.into_any()
                        }
                    })
                    .collect_view();
                view! { <span class="letter-pair">{letters}</span> }
            })
            .collect_view()
    };
    let label = move || {
        let row = |place: usize| -> String {
            let letters = stacks.get().into_iter().take(SHOWN);
            letters
                .filter_map(|stack| stack.chars().nth(place))
                .collect()
        };
        let rows = [row(0), row(1), row(2)].map(|row| (!row.is_empty()).then_some(row));
        match rows {
            [Some(plain), Some(key), Some(result)] => {
                format!("{plain} with the key letters {key} is written as {result}")
            }
            [Some(plain), Some(result), None] => format!("{plain} is written as {result}"),
            _ => "No letters yet".to_string(),
        }
    };
    view! {
        <div class="letter-pairs letter-stacks" class:in-twos=twos role="img" aria-label=label>
            {shown}
        </div>
    }
}
