use leptos::prelude::*;

use crate::{
    algorithms::aes::encryption_states,
    components::{
        icon::{GlyphView, PADLOCK, SPEECH},
        panel::{BlockField, Panel, block_from},
        step_player::StepPlayer,
    },
};

const KEY: &[u8; 16] = b"only Asha+Bharat";

/// What happens at each step, without and with encryption.
const STEPS: [[&str; 2]; 5] = [
    [
        "Asha writes a message to Bharat.",
        "Asha writes a message to Bharat.",
    ],
    [
        "She sends it just as it is.",
        "She encrypts it with a key that only she and Bharat have.",
    ],
    [
        "It passes Eve on the way. Eve reads every word.",
        "It passes Eve on the way. Eve can copy it, but without the key she cannot read it.",
    ],
    ["It reaches Bharat.", "It reaches Bharat, still encrypted."],
    [
        "Bharat reads it. So did Eve.",
        "Bharat decrypts it with the same key. Only he and Asha have read it.",
    ],
];

/// Place of the packet at each step, in halves of the way.
const PLACES: [u8; 5] = [0, 0, 1, 2, 2];

fn is_locked(encrypted: bool, step: usize) -> bool {
    encrypted && (1..4).contains(&step)
}

/// A message travels past an eavesdropper, with or without encryption.
#[component]
pub fn SendMessageDemo() -> impl IntoView {
    let message = RwSignal::new("Meet me at nine".to_string());
    let encrypted = RwSignal::new(true);
    let step = RwSignal::new(0_usize);
    let locked = Memo::new(move |_| is_locked(encrypted.get(), step.get()));

    let contents = move || {
        let block = block_from(&message.read());
        if locked.get() {
            // Column by column, which is the order of the bytes.
            let state = encryption_states(&block, KEY)[11];
            let bytes: Vec<String> = (0..16)
                .map(|place| format!("{:02x}", state[place % 4][place / 4]))
                .collect();
            bytes.join(" ")
        } else {
            block
                .map(char::from)
                .iter()
                .collect::<String>()
                .trim_end()
                .to_string()
        }
    };
    let people = ["Asha", "Eve", "Bharat"]
        .into_iter()
        .zip(0_u8..)
        .map(|(name, place)| {
            view! {
                <li class:here=move || PLACES[step.get()] == place>{name}</li>
            }
        })
        .collect_view();

    view! {
        <Panel id="send" title="Watch: a message on its way">
            <BlockField id="send-text" label="Message from Asha" value=message />
            <label class="check">
                <input
                    type="checkbox"
                    prop:checked=encrypted
                    on:change:target=move |ev| encrypted.set(ev.target().checked())
                />
                "Encrypt it first, with AES"
            </label>
            <div class="journey">
                <ol>{people}</ol>
                <div class="journey-line">
                    <div
                        class="journey-packet"
                        style=move || {
                            format!("transform: translateX(calc(50% * {}))", PLACES[step.get()])
                        }
                    >
                        <span class:locked=locked>
                            {move || {
                                let glyph = if locked.get() { PADLOCK } else { SPEECH };
                                view! { <GlyphView glyph /> }
                            }}
                        </span>
                    </div>
                </div>
            </div>
            <p class="demo-label" id="send-contents">
                "What anyone sees in the packet now"
            </p>
            <output for="send-text" aria-labelledby="send-contents">
                {contents}
            </output>
            <p class="step-text">{move || STEPS[step.get()][usize::from(encrypted.get())]}</p>
            <StepPlayer step last=STEPS.len() - 1 />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eve_only_ever_sees_a_locked_message_when_it_is_encrypted() {
        let at_eve = PLACES.iter().position(|place| *place == 1).unwrap();
        assert!(is_locked(true, at_eve));
        assert!(!is_locked(false, at_eve));
        assert!(!is_locked(true, 0) && !is_locked(true, STEPS.len() - 1));
    }
}
