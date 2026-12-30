//! The ciphers that move letters: scytale, rail fence and columns.

use leptos::prelude::*;

use crate::{
    algorithms::transposition::{
        column_order, column_ranks, letters, rail_of, rail_order, rearrange, restore, scytale_order,
    },
    components::{
        badge::{Badge, Status},
        letter_grid::{Layout, LetterGrid},
        panel::{Panel, RangeField, ResultField, TextField},
        step_player::StepPlayer,
    },
};

/// Most letters in a picture. A zigzag is one long row, so it has room for fewer.
const SHOWN: usize = 48;
const SHOWN_RAILS: usize = 18;

fn scytale_layout(len: usize, around: usize) -> Layout {
    let row = len.div_ceil(around.max(1)).max(1);
    let places = (0..len).map(|place| (place / row, place % row)).collect();
    Layout::new(places, &scytale_order(len, around), |place| place.1)
}

fn rail_layout(len: usize, rails: usize) -> Layout {
    let places = (0..len)
        .map(|place| (rail_of(place, rails), place))
        .collect();
    Layout::new(places, &rail_order(len, rails), |place| place.0)
}

/// Without a keyword, the letters are written and read in plain rows.
fn column_layout(len: usize, keyword: &str) -> Layout {
    let columns = column_ranks(keyword).len();
    let row = if columns == 0 { 12 } else { columns };
    let places = (0..len).map(|place| (place / row, place % row)).collect();
    Layout::new(places, &column_order(len, keyword), |place| {
        if columns == 0 { place.0 } else { place.1 }
    })
}

fn moved(text: &str, order: impl Fn(usize) -> Vec<usize>) -> String {
    let letters = letters(text);
    rearrange(&letters, &order(letters.len())).iter().collect()
}

/// The picture, its steps, and the result for the whole message.
#[component]
fn Picture(
    message: RwSignal<String>,
    shown: usize,
    #[prop(into)] layout: Callback<usize, Layout>,
    #[prop(into)] ciphertext: Signal<String>,
    id: &'static str,
    inputs: &'static str,
) -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let written = Signal::derive(move || {
        let mut letters = letters(&message.read());
        letters.truncate(shown);
        letters
    });
    let layout = Signal::derive(move || layout.run(written.read().len()));
    Effect::new(move |_| {
        layout.track();
        step.set(0);
    });
    let note = move || {
        if written.read().is_empty() {
            "Type a message with the letters A to Z. Other signs are left out.".to_string()
        } else if ciphertext.read().len() > shown {
            format!(
                "The picture treats the first {shown} letters as a message of their own. The result below uses every letter."
            )
        } else {
            "Only the letters A to Z are used. Each step reads the next group.".to_string()
        }
    };
    view! {
        <LetterGrid letters=written layout step />
        <StepPlayer step last=Signal::derive(move || layout.read().steps()) />
        <p class="demo-note">{note}</p>
        <ResultField id label="Ciphertext" inputs value=ciphertext />
    }
}

/// What someone without the key sees when trying every size.
#[component]
fn EveryKey(
    id: &'static str,
    label: &'static str,
    #[prop(into)] ciphertext: Signal<String>,
    max: usize,
    order: fn(usize, usize) -> Vec<usize>,
) -> impl IntoView {
    let attempts = move || {
        let ciphertext: Vec<char> = ciphertext.read().chars().collect();
        (2..=max)
            .map(|size| {
                let guess: String = restore(&ciphertext, &order(ciphertext.len(), size))
                    .iter()
                    .collect();
                view! {
                    <li>
                        <span class="attempt-key">{size}</span>
                        <span>{guess}</span>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <p class="demo-label" id=id>
            {label}
        </p>
        <ul class="attempts" aria-labelledby=id>
            {attempts}
        </ul>
    }
}

/// A strip of writing wound round a rod.
#[component]
pub fn ScytaleDemo() -> impl IntoView {
    let message = RwSignal::new("Meet me at the river at nine".to_string());
    let around = RwSignal::new(4_u8);
    let size = move || usize::from(around.get());
    let ciphertext =
        Signal::derive(move || moved(&message.read(), |len| scytale_order(len, size())));
    view! {
        <Panel id="scytale" title="Try it: write along a rod">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "The rows are written along the rod. Unwinding the strip reads down each column."
            </p>
            <TextField id="scytale-message" label="Message" value=message />
            <RangeField id="scytale-key" label="Rows around the rod" min=2 max=8 value=around />
            <Picture
                message
                shown=SHOWN
                layout=move |len| scytale_layout(len, size())
                ciphertext
                id="scytale-result"
                inputs="scytale-message scytale-key"
            />
            <EveryKey
                id="scytale-attack"
                label="Eve has no rod of the right size, so she tries them all"
                ciphertext
                max=8
                order=scytale_order
            />
        </Panel>
    }
}

/// A message written in a zigzag.
#[component]
pub fn RailFenceDemo() -> impl IntoView {
    let message = RwSignal::new("Bring the blue bag".to_string());
    let rails = RwSignal::new(3_u8);
    let size = move || usize::from(rails.get());
    let ciphertext = Signal::derive(move || moved(&message.read(), |len| rail_order(len, size())));
    view! {
        <Panel id="rail-fence" title="Try it: write in a zigzag">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "Write down and up across the rails, then read one rail after another."
            </p>
            <TextField id="rail-fence-message" label="Message" value=message />
            <RangeField id="rail-fence-key" label="Rails" min=2 max=6 value=rails />
            <Picture
                message
                shown=SHOWN_RAILS
                layout=move |len| rail_layout(len, size())
                ciphertext
                id="rail-fence-result"
                inputs="rail-fence-message rail-fence-key"
            />
            <EveryKey
                id="rail-fence-attack"
                label="Eve tries every number of rails"
                ciphertext
                max=6
                order=rail_order
            />
        </Panel>
    }
}

/// A message written in rows under a keyword.
#[component]
pub fn ColumnsDemo() -> impl IntoView {
    let message = RwSignal::new("The parcel is under the third seat".to_string());
    let keyword = RwSignal::new("MANGO".to_string());
    let ciphertext =
        Signal::derive(move || moved(&message.read(), |len| column_order(len, &keyword.read())));
    let order = move || {
        let letters = letters(&keyword.read());
        if letters.is_empty() {
            return "Without a letter from A to Z in the keyword, nothing moves.".to_string();
        }
        let order: Vec<String> = column_ranks(&keyword.read())
            .into_iter()
            .map(|column| format!("{} (column {})", letters[column], column + 1))
            .collect();
        format!("Read the columns in this order: {}.", order.join(", "))
    };
    view! {
        <Panel id="columns" title="Try it: let a keyword order the columns">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "Write in rows as wide as the keyword. Read the columns in the alphabetical order of its letters."
            </p>
            <TextField id="columns-message" label="Message" value=message />
            <div class="block-field">
                <label for="columns-key">"Keyword, up to 12 letters"</label>
                <input
                    id="columns-key"
                    type="text"
                    maxlength="12"
                    autocomplete="off"
                    spellcheck="false"
                    prop:value=keyword
                    on:input:target=move |ev| keyword.set(ev.target().value())
                />
            </div>
            <p class="demo-note" aria-live="polite">
                {order}
            </p>
            <Picture
                message
                shown=SHOWN
                layout=move |len| column_layout(len, &keyword.read())
                ciphertext
                id="columns-result"
                inputs="columns-message columns-key"
            />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_reads_one_column_or_rail() {
        assert_eq!(scytale_layout(22, 4).steps(), 6);
        assert_eq!(rail_layout(15, 3).steps(), 3);
        assert_eq!(column_layout(28, "MANGO").steps(), 5);
    }

    #[test]
    fn extreme_sizes_still_draw() {
        for len in [0, 1, 2, 48] {
            for size in 0..=12 {
                let keyword = "BANANABANANA".get(..size).unwrap();
                for layout in [
                    scytale_layout(len, size),
                    rail_layout(len, size),
                    column_layout(len, keyword),
                ] {
                    assert!(layout.steps() <= len);
                    assert_eq!(layout.steps() == 0, len == 0);
                }
            }
        }
    }
}
