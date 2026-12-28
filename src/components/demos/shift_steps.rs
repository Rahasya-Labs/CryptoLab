use leptos::prelude::*;

use crate::{
    algorithms::shift::{decrypt, encrypt},
    components::{alphabet_strip::AlphabetStrip, panel::Panel, step_player::StepPlayer},
};

const KEY: u8 = 7;

/// Undoes a shift cipher one place at a time, until the message appears.
#[component]
pub fn ShiftStepsDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let ciphertext = encrypt("Meet me at the station at nine", KEY);
    let undone = move || step.get() as u8;

    view! {
        <Panel id="shift-steps" title="Watch: undo a shift">
            <p class="demo-status">
                {format!(
                    "This message was shifted by {KEY}. Each step moves every letter back one place.",
                )}
            </p>
            <p class="moving-text">{move || decrypt(&ciphertext, undone())}</p>
            <AlphabetStrip key=Signal::derive(move || KEY - undone()) />
            <p class="demo-note">
                "Top row: the original letter. Bottom row: how it is written at this step."
            </p>
            <StepPlayer step last=usize::from(KEY) />
        </Panel>
    }
}
