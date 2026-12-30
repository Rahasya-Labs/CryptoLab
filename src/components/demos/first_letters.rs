use leptos::prelude::*;

use crate::components::panel::{Panel, ResultField, TextField};

/// A word split into its first letter and the rest. Signs in front stay with neither.
fn split_word(word: &str) -> Option<(char, &str)> {
    let mut letters = word
        .trim_start_matches(|c: char| c.is_ascii_punctuation())
        .chars();
    let first = letters.next()?;
    Some((first.to_ascii_uppercase(), letters.as_str()))
}

fn first_letters(text: &str) -> String {
    text.split_whitespace()
        .filter_map(|word| Some(split_word(word)?.0))
        .collect()
}

/// A message hidden in the first letters of an ordinary note.
#[component]
pub fn FirstLettersDemo() -> impl IntoView {
    let cover = RwSignal::new("Nisha arrived Monday. Arjun stays till eight.".to_string());
    let marked = move || {
        let cover = cover.get();
        cover
            .split_whitespace()
            .filter_map(split_word)
            .map(|(first, rest)| {
                view! {
                    <strong>{first}</strong>
                    {rest.to_string()}
                    " "
                }
            })
            .collect_view()
    };
    view! {
        <Panel id="first-letters" title="Try it: hide a word in a note">
            <p class="demo-status">
                "Read the note, then read only the first letter of each word. Now write your own."
            </p>
            <TextField id="first-letters-cover" label="An ordinary note" value=cover />
            <p class="hidden-word">{marked}</p>
            <ResultField
                id="first-letters-result"
                label="First letters"
                inputs="first-letters-cover"
                value=Signal::derive(move || first_letters(&cover.read()))
            />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_letters_spell_the_word() {
        assert_eq!(
            first_letters("Nisha arrived Monday. Arjun stays till eight."),
            "NAMASTE"
        );
        assert_eq!(first_letters("  (so) - नमन 🙂 "), "Sन🙂");
        assert_eq!(first_letters(""), "");
    }
}
