use std::time::Duration;

use leptos::prelude::*;

use crate::{algorithms::shift::encrypt, motion::Motion};

const KEY: usize = 7;
const TICK: Duration = Duration::from_millis(45);

/// How many places the letter at `index` is still shifted by at `tick`.
/// Letters come right from left to right, two at a time.
fn still_shifted(index: usize, tick: usize) -> usize {
    (KEY + index / 2).saturating_sub(tick).min(KEY)
}

/// Text that arrives as a shift cipher and decrypts itself once. The letters on the
/// way are real: each is the right letter moved by up to 7 places.
#[component]
pub fn Decipher(text: &'static str) -> impl IntoView {
    let letters = text.chars().count();
    let motion = use_context::<Motion>().is_some_and(Motion::is_on_untracked);
    let end = KEY + letters / 2;
    let tick = RwSignal::new(if motion { 0 } else { end });

    Effect::new(move |_| {
        if tick.get() < end {
            let next = set_timeout_with_handle(move || tick.update(|tick| *tick += 1), TICK);
            on_cleanup(move || {
                if let Ok(timer) = next {
                    timer.clear();
                }
            });
        }
    });

    // Each letter keeps the width of its final form, so nothing on the page shifts.
    let moving = move || {
        let mut index = 0;
        text.split(' ')
            .map(|word| {
                let letters = word
                    .chars()
                    .map(|letter| {
                        let place = index;
                        index += 1;
                        view! {
                            <span class="decipher-letter">
                                <span>{letter}</span>
                                <span>
                                    {move || {
                                        let shift = still_shifted(place, tick.get()) as u8;
                                        encrypt(letter.encode_utf8(&mut [0; 4]), shift)
                                    }}
                                </span>
                            </span>
                        }
                    })
                    .collect_view();
                index += 1;
                view! {
                    <span class="decipher-word">{letters}</span>
                    " "
                }
            })
            .collect_view()
    };
    let done = Memo::new(move |_| tick.get() >= end);
    move || {
        if done.get() {
            text.into_any()
        } else {
            view! {
                <span class="visually-hidden">{text}</span>
                <span aria-hidden="true">{moving()}</span>
            }
            .into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_settle_from_left_to_right() {
        assert_eq!([still_shifted(0, 0), still_shifted(40, 0)], [KEY, KEY]);
        assert_eq!([still_shifted(0, 7), still_shifted(6, 7)], [0, 3]);
        assert_eq!(still_shifted(41, KEY + 41 / 2), 0);
    }
}
