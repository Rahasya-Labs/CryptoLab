//! Interactive demos that lessons place with a marker.

mod cipher_wheel;
mod compare_hashes;
mod encoding;
mod hanuman;
mod send_message;
mod shift;
mod shift_rows;
mod shift_steps;
mod timeline;
mod try_every_key;
mod xor;

use leptos::prelude::*;

use crate::lessons::{
    body::Demo,
    history::{EARLY, MODERN},
};

#[component]
pub fn DemoView(demo: Demo) -> impl IntoView {
    match demo {
        Demo::Shift => view! { <shift::ShiftDemo /> }.into_any(),
        Demo::CipherWheel => view! { <cipher_wheel::CipherWheelDemo /> }.into_any(),
        Demo::SendMessage => view! { <send_message::SendMessageDemo /> }.into_any(),
        Demo::Hanuman => view! { <hanuman::HanumanDemo /> }.into_any(),
        Demo::Encoding => view! { <encoding::EncodingDemo /> }.into_any(),
        Demo::TimelineEarly => view! { <timeline::Timeline events=EARLY /> }.into_any(),
        Demo::TimelineModern => view! { <timeline::Timeline events=MODERN /> }.into_any(),
        Demo::TryEveryKey => view! { <try_every_key::TryEveryKeyDemo /> }.into_any(),
        Demo::ShiftSteps => view! { <shift_steps::ShiftStepsDemo /> }.into_any(),
        Demo::ShiftRows => view! { <shift_rows::ShiftRowsDemo /> }.into_any(),
        Demo::Xor => view! { <xor::XorDemo /> }.into_any(),
        Demo::CompareHashes => view! { <compare_hashes::CompareHashesDemo /> }.into_any(),
    }
}
