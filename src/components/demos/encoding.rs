use leptos::prelude::*;

use crate::{
    algorithms::{
        encoding::{base64, utf8_hex},
        shift::encrypt,
    },
    components::panel::{Panel, ResultField, TextField},
};

const KEY: u8 = 3;

#[component]
pub fn EncodingDemo() -> impl IntoView {
    let message = RwSignal::new("Namaste".to_string());

    view! {
        <Panel id="encoding" title="Try it: one message, three disguises">
            <p class="demo-status">"None of these protects real data."</p>
            <TextField id="encoding-message" label="Message" value=message />
            <ResultField
                id="encoding-hex"
                label="UTF-8 bytes (encoding, no key)"
                inputs="encoding-message"
                value=Signal::derive(move || utf8_hex(&message.read()))
            />
            <ResultField
                id="encoding-base64"
                label="Base64 (encoding, no key)"
                inputs="encoding-message"
                value=Signal::derive(move || base64(message.read().as_bytes()))
            />
            <ResultField
                id="encoding-shift"
                label=format!("Shift cipher (weak encryption, key {KEY})")
                inputs="encoding-message"
                value=Signal::derive(move || encrypt(&message.read(), KEY))
            />
            <p class="demo-note">
                "Try typing " <span lang="hi">"नमस्ते"</span> ". Each part of a Devanagari letter takes three bytes, and the shift cipher leaves it unchanged because it only knows A to Z."
            </p>
        </Panel>
    }
}
