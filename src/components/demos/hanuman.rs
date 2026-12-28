use leptos::prelude::*;

use crate::components::{panel::Panel, puppet::Puppet};

/// Hanuman carries Rama's ring to Sita: a story about knowing who sent a message.
#[component]
pub fn HanumanDemo() -> impl IntoView {
    let there = RwSignal::new(false);

    view! {
        <Panel id="hanuman" title="Watch: Hanuman carries the ring">
            <Puppet there />
            <p class="step-text" role="status">
                {move || {
                    if there.get() {
                        "Hanuman flies to Lanka. When Sita sees Rama’s name on the ring, she trusts the messenger."
                    } else {
                        "Sita has never met Hanuman. Rama gives him a ring that bears his name."
                    }
                }}
            </p>
            <div>
                <button
                    type="button"
                    class="button button-primary"
                    on:click=move |_| there.update(|there| *there = !*there)
                >
                    {move || if there.get() { "Fly back" } else { "Fly to Lanka" }}
                </button>
            </div>
        </Panel>
    }
}
