use leptos::prelude::*;

use crate::{
    algorithms::aes::encryption_states,
    components::{
        panel::{BlockField, block_from},
        step_player::StepPlayer,
    },
};

const KEY: &[u8; 16] = b"CryptoLab sample";
const LAST: usize = 11;

fn explain(step: usize) -> String {
    match step {
        0 => "Your message fills the grid from top to bottom, column by column.".into(),
        1 => "The secret key is mixed in. From here on, only the key can undo it.".into(),
        LAST => "Round 10 of 10. This is the ciphertext. Step back to decrypt it.".into(),
        step => format!(
            "Round {} of 10. Every byte is swapped, moved and mixed.",
            step - 1
        ),
    }
}

/// The reader's own message going through real AES-128, round by round.
#[component]
pub fn StateFigure() -> impl IntoView {
    let message = RwSignal::new("Namaste, duniya!".to_string());
    let step = RwSignal::new(0_usize);
    let states = Memo::new(move |_| encryption_states(&block_from(&message.read()), KEY));
    // A new message starts from the beginning.
    Effect::new(move |before: Option<()>| {
        message.track();
        if before.is_some() {
            step.set(0);
        }
    });

    let rows = (0..4)
        .map(|row| {
            let cells = (0..4)
                .map(|column| {
                    let byte = move || states.with(|states| states[step.get()][row][column]);
                    let character = move || {
                        (step.get() == 0).then(|| match byte() {
                            b' ' => view! { <span class="cell-char cell-space">"space"</span> }.into_any(),
                            byte => {
                                view! { <span class="cell-char">{char::from(byte).to_string()}</span> }
                                    .into_any()
                            }
                        })
                    };
                    view! {
                        <td
                            // Two names for one animation, so that each step starts it again.
                            class=move || {
                                let turn = match step.get() {
                                    0 => "",
                                    step if step % 2 == 1 => "turn-a",
                                    _ => "turn-b",
                                };
                                format!("column-{column} {turn}")
                            }
                            style=format!("--order: {}", row + 4 * column)
                        >
                            {character}
                            <span class="cell-hex">{move || format!("{:02x}", byte())}</span>
                        </td>
                    }
                })
                .collect_view();
            view! { <tr>{cells}</tr> }
        })
        .collect_view();

    view! {
        <figure class="state-figure">
            <BlockField id="state-message" label="Type a message, then encrypt it" value=message />
            <table aria-label="The message as a 4 by 4 AES state matrix">
                <tbody>{rows}</tbody>
            </table>
            <figcaption>{move || explain(step.get())}</figcaption>
            <StepPlayer step last=LAST />
        </figure>
    }
}
