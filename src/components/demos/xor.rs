use leptos::prelude::*;

use crate::components::{bit_row::BitRow, panel::Panel};

/// Two bytes the reader can edit, and their XOR.
#[component]
pub fn XorDemo() -> impl IntoView {
    let message = RwSignal::new(b'N');
    let key = RwSignal::new(0b0010_1010_u8);
    let result = Signal::derive(move || message.get() ^ key.get());

    view! {
        <Panel id="xor" title="Try it: flip bits with XOR">
            <p class="demo-status">
                "Press a square to flip it. The result is 1 only where the message and the key differ."
            </p>
            <div class="xor">
                <BitRow label="Message" value=message on_flip=message />
                <BitRow label="Key" value=key on_flip=key />
                <BitRow label="Result" value=result />
            </div>
            <p class="visually-hidden" aria-live="polite">
                {move || format!("Result {:08b}", result.get())}
            </p>
            <p class="demo-note">
                "The message starts as the letter N. The code beside each name is the same byte written in hexadecimal."
            </p>
        </Panel>
    }
}
