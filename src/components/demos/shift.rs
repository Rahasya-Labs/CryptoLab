use leptos::prelude::*;

use crate::{
    algorithms::shift::encrypt,
    components::{
        badge::{Badge, Status},
        panel::{Panel, RangeField, ResultField, TextField},
    },
};

#[component]
pub fn ShiftDemo() -> impl IntoView {
    let message = RwSignal::new("Namaste, duniya!".to_string());
    let key = RwSignal::new(3_u8);

    view! {
        <Panel id="shift" title="Try it: shift the alphabet">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "A historical cipher. Never use it for real secrets."
            </p>
            <TextField id="shift-message" label="Plaintext" value=message />
            <RangeField id="shift-key" label="Key" max=25 value=key />
            <ResultField
                id="shift-result"
                label="Ciphertext"
                inputs="shift-message shift-key"
                value=Signal::derive(move || encrypt(&message.read(), key.get()))
            />
            <p class="demo-note">
                "Only the letters A to Z shift. Everything else stays as it is. With key 3, A becomes D, B becomes E, and Z wraps round to C."
            </p>
        </Panel>
    }
}
