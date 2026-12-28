use leptos::prelude::*;

use crate::{
    algorithms::shift::{decrypt, encrypt},
    components::panel::{Panel, TextField},
};

#[component]
pub fn TryEveryKeyDemo() -> impl IntoView {
    let ciphertext = RwSignal::new(encrypt("Meet me at the station at nine", 7));
    let attempts = move || {
        (0..26_u8)
            .map(|key| {
                view! {
                    <li>
                        <span class="attempt-key">
                            <span class="visually-hidden">"Key "</span>
                            {key}
                        </span>
                        <span>{decrypt(&ciphertext.read(), key)}</span>
                    </li>
                }
            })
            .collect_view()
    };

    view! {
        <Panel id="keys" title="Try it: break a shift cipher">
            <p class="demo-status">"You do not have the key, so try all of them."</p>
            <TextField id="keys-ciphertext" label="Ciphertext" value=ciphertext />
            <p class="demo-label" id="keys-result">
                "Decrypted with each key from 0 to 25. Which line can you read?"
            </p>
            <ul class="attempts" aria-labelledby="keys-result">
                {attempts}
            </ul>
        </Panel>
    }
}
