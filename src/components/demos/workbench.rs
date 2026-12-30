use leptos::prelude::*;

use crate::{
    algorithms::{
        frequency::{ENGLISH, WORKBENCH, counts},
        substitution::Alphabet,
    },
    components::{
        letter_bars::{LetterBars, ranked},
        panel::Panel,
    },
};

const KEYWORD: &str = "YAMUNA";

/// The reader's plain letter for each cipher letter, A to Z.
type Guesses = [Option<u8>; 26];

fn guess_for(letter: char, guesses: &Guesses) -> Option<char> {
    let place = usize::from(letter as u8 - b'A');
    guesses[place].map(char::from)
}

/// The message as far as it is guessed, with a dot for each unknown letter.
fn apply_guesses(ciphertext: &str, guesses: &Guesses) -> String {
    ciphertext
        .chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                guess_for(c, guesses).unwrap_or('·')
            } else {
                c
            }
        })
        .collect()
}

/// Plain letters that are guessed for more than one cipher letter.
fn clashes(guesses: &Guesses) -> Vec<u8> {
    (b'A'..=b'Z')
        .filter(|&letter| {
            guesses
                .iter()
                .filter(|&&guess| guess == Some(letter))
                .count()
                > 1
        })
        .collect()
}

/// The most common cipher letter that is missing or wrong, and its plain letter.
fn next_hint(ciphertext: &str, key: &Alphabet, guesses: &Guesses) -> Option<(u8, u8)> {
    ranked(&counts(ciphertext))
        .into_iter()
        .filter(|bar| bar.1 > 0)
        .find_map(|(cipher, _)| {
            let plain = key.decrypt(&cipher).as_bytes()[0];
            let cipher = cipher.as_bytes()[0];
            (guesses[usize::from(cipher - b'A')] != Some(plain)).then_some((cipher, plain))
        })
}

/// A guided break of a substitution cipher. It never fills in more than one letter at a time.
#[component]
pub fn WorkbenchDemo() -> impl IntoView {
    let key = Alphabet::from_keyword(KEYWORD);
    let ciphertext = StoredValue::new(key.encrypt(&WORKBENCH.to_ascii_uppercase()));
    let guesses = RwSignal::new([None; 26] as Guesses);
    let hint = RwSignal::new(None::<(u8, u8)>);
    let next = move || ciphertext.with_value(|text| next_hint(text, &key, &guesses.read()));

    let common = ranked(&ciphertext.with_value(|text| counts(text)));
    let most = common[0].1;
    let present: Vec<_> = common.iter().filter(|bar| bar.1 > 0).cloned().collect();
    let total = present.len();
    let english = ranked(&ENGLISH.map(u32::from));
    let english_most = english[0].1;

    let status = move || {
        if next().is_none() {
            return "Solved. You never tried a single key.".to_string();
        }
        let clashes = clashes(&guesses.read());
        if let Some(&letter) = clashes.first() {
            return format!(
                "You used {} for more than one letter, so at least one of them is wrong.",
                char::from(letter)
            );
        }
        if let Some((cipher, plain)) = hint.get() {
            return format!("{} stands for {}.", char::from(cipher), char::from(plain));
        }
        let filled = guesses.read().iter().flatten().count();
        format!("{filled} of {total} letters filled in.")
    };
    let set = move |cipher: u8, guess: Option<u8>| {
        guesses.update(|guesses| guesses[usize::from(cipher - b'A')] = guess);
    };

    let fields = present
        .into_iter()
        .map(|(name, count)| {
            let cipher = name.as_bytes()[0];
            let guess = move || guesses.read()[usize::from(cipher - b'A')];
            let shown = move || guess().map(|letter| char::from(letter).to_string());
            let clash =
                move || guess().is_some_and(|letter| clashes(&guesses.read()).contains(&letter));
            view! {
                <label class="guess">
                    <span>
                        <strong>{name}</strong>
                        <span class="visually-hidden">", seen "</span>
                        " "
                        {count}
                        <span class="visually-hidden">" times, stands for"</span>
                    </span>
                    <input
                        type="text"
                        autocomplete="off"
                        autocapitalize="characters"
                        spellcheck="false"
                        aria-invalid=move || clash().to_string()
                        prop:value=move || shown().unwrap_or_default()
                        on:focus:target=move |ev| ev.target().select()
                        on:input:target=move |ev| {
                            let typed = ev.target().value();
                            let letter = typed.bytes().rfind(u8::is_ascii_alphabetic);
                            hint.set(None);
                            set(cipher, letter.map(|letter| letter.to_ascii_uppercase()));
                            ev.target().set_value(&shown().unwrap_or_default());
                        }
                    />
                    <span class="guess-clash" aria-hidden="true">
                        {move || clash().then_some("twice")}
                    </span>
                </label>
            }
        })
        .collect_view();

    let words = ciphertext.with_value(|text| {
        text.split_whitespace()
            .map(|word| {
                let letters = word
                    .chars()
                    .map(|c| {
                        let above = move || {
                            if c.is_ascii_uppercase() {
                                guess_for(c, &guesses.read()).unwrap_or('·')
                            } else {
                                c
                            }
                        };
                        view! {
                            <span>
                                <strong>{above}</strong>
                                {c}
                            </span>
                        }
                    })
                    .collect_view();
                view! { <span class="guess-word">{letters}</span> }
            })
            .collect_view()
    });

    let version = move || {
        let text = ciphertext.with_value(|text| apply_guesses(text, &guesses.read()));
        format!("Your version, with a dot for each unknown letter: {text}")
    };

    view! {
        <Panel id="workbench" title="Try it: break the message">
            <p class="demo-status">
                "Every letter was swapped for another. You do not have the key, but you can count."
            </p>
            <LetterBars
                title="Ordinary English, most common first"
                bars=english
                top=english_most
            />
            <LetterBars title="This message, most common first" bars=common top=most />
            <p class="demo-label" id="workbench-text">
                "The message. Your guesses appear above it."
            </p>
            // It scrolls on a phone, so the keyboard must be able to reach it.
            <div class="guess-text" role="img" tabindex="0" aria-label=version>
                {words}
            </div>
            <p class="visually-hidden">
                "Ciphertext: "
                {ciphertext.get_value()}
            </p>
            <p class="demo-label" id="workbench-guesses">
                "Each letter of the message, and how often it is seen. What does it stand for?"
            </p>
            <div class="guesses" role="group" aria-labelledby="workbench-guesses">
                {fields}
            </div>
            <p class="guess-status" aria-live="polite">
                {status}
            </p>
            <div class="guess-buttons">
                <button
                    type="button"
                    class="button"
                    aria-disabled=move || next().is_none().to_string()
                    on:click=move |_| {
                        if let Some((cipher, plain)) = next() {
                            set(cipher, Some(plain));
                            hint.set(Some((cipher, plain)));
                        }
                    }
                >
                    "Show me one letter"
                </button>
                <button
                    type="button"
                    class="button"
                    on:click=move |_| {
                        hint.set(None);
                        guesses.set([None; 26]);
                    }
                >
                    "Start again"
                </button>
            </div>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn puzzle() -> (Alphabet, String, String) {
        let key = Alphabet::from_keyword(KEYWORD);
        let plain = WORKBENCH.to_ascii_uppercase();
        (key, key.encrypt(&plain), plain)
    }

    #[test]
    fn no_letter_of_the_message_stands_for_itself() {
        let (_, ciphertext, plain) = puzzle();
        let mut pairs = ciphertext.chars().zip(plain.chars());
        assert!(pairs.all(|(c, p)| c != p || !c.is_ascii_uppercase()));
    }

    #[test]
    fn unknown_letters_are_dots() {
        let mut guesses = [None; 26];
        guesses[1] = Some(b'E');
        assert_eq!(apply_guesses("AB, C.", &guesses), "·E, ·.");
    }

    #[test]
    fn the_same_guess_twice_is_a_clash() {
        let mut guesses = [None; 26];
        guesses[3] = Some(b'E');
        assert!(clashes(&guesses).is_empty());
        guesses[7] = Some(b'E');
        assert_eq!(clashes(&guesses), [b'E']);
    }

    #[test]
    fn hints_solve_the_message() {
        let (key, ciphertext, plain) = puzzle();
        let mut guesses = [None; 26];
        guesses[0] = Some(b'Q');
        let mut hints = 0;
        while let Some((cipher, letter)) = next_hint(&ciphertext, &key, &guesses) {
            guesses[usize::from(cipher - b'A')] = Some(letter);
            hints += 1;
        }
        assert_eq!(hints, 22);
        assert_eq!(apply_guesses(&ciphertext, &guesses), plain);
    }
}
