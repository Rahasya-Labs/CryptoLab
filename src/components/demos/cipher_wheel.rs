use leptos::prelude::*;

use crate::{
    algorithms::shift::encrypt,
    components::{
        badge::{Badge, Status},
        cipher_wheel::CipherWheel,
        panel::{Panel, RangeField, ResultField, TextField},
    },
};

#[component]
pub fn CipherWheelDemo() -> impl IntoView {
    let message = RwSignal::new("Meet me at nine".to_string());
    let key = RwSignal::new(3_u8);

    view! {
        <Panel id="wheel" title="Try it: turn the cipher wheel">
            <p class="demo-status">
                <Badge status=Status::Broken />
                "Drag the inner ring. Read a letter on the outer ring, and write the one below it."
            </p>
            <div class="wheel-layout">
                <CipherWheel key />
                <div class="wheel-fields">
                    <TextField id="wheel-message" label="Plaintext" value=message />
                    <RangeField id="wheel-key" label="Key" max=25 value=key />
                    <ResultField
                        id="wheel-result"
                        label="Ciphertext"
                        inputs="wheel-message wheel-key"
                        value=Signal::derive(move || encrypt(&message.read(), key.get()))
                    />
                </div>
            </div>
        </Panel>
    }
}
