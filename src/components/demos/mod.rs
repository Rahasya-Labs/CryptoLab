//! Interactive demos that lessons place with a marker.

mod cipher_wheel;
mod clock;
mod compare_hashes;
mod des;
mod encoding;
mod first_letters;
mod hanuman;
mod homophones;
mod horse_verse;
mod ladder;
pub mod moving_letters;
mod polybius;
mod send_message;
mod shift;
mod shift_rows;
mod shift_steps;
mod squares;
mod substitution;
mod timeline;
mod try_every_key;
mod two_letters;
mod workbench;
mod xor;

use leptos::prelude::*;

use crate::lessons::{
    body::Demo,
    history::{DES, EARLY, MODERN},
};

#[component]
pub fn DemoView(demo: Demo) -> impl IntoView {
    match demo {
        Demo::Clock => view! { <clock::ClockDemo /> }.into_any(),
        Demo::Squares => view! { <squares::SquaresDemo /> }.into_any(),
        Demo::Ladder => view! { <ladder::LadderDemo /> }.into_any(),
        Demo::TwoLetters => view! { <two_letters::TwoLettersDemo /> }.into_any(),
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
        Demo::FirstLetters => view! { <first_letters::FirstLettersDemo /> }.into_any(),
        Demo::Scytale => view! { <moving_letters::ScytaleDemo /> }.into_any(),
        Demo::RailFence => view! { <moving_letters::RailFenceDemo /> }.into_any(),
        Demo::Columns => view! { <moving_letters::ColumnsDemo /> }.into_any(),
        Demo::HorseVerse => view! { <horse_verse::HorseVerseDemo /> }.into_any(),
        Demo::Substitution => view! { <substitution::SubstitutionDemo /> }.into_any(),
        Demo::Polybius => view! { <polybius::PolybiusDemo /> }.into_any(),
        Demo::Workbench => view! { <workbench::WorkbenchDemo /> }.into_any(),
        Demo::Homophones => view! { <homophones::HomophonesDemo /> }.into_any(),
        Demo::DesHistory => view! { <timeline::Timeline events=DES /> }.into_any(),
        Demo::DesJourney => view! { <des::journey::JourneyDemo /> }.into_any(),
        Demo::DesRound => view! { <des::round::RoundDemo /> }.into_any(),
        Demo::DesMixer => view! { <des::mixer::MixerDemo /> }.into_any(),
        Demo::DesSBox => view! { <des::s_box::SBoxDemo /> }.into_any(),
        Demo::DesKeys => view! { <des::keys::KeysDemo /> }.into_any(),
        Demo::DesMachine => view! { <des::machine::MachineDemo /> }.into_any(),
        Demo::DesAvalanche => view! { <des::avalanche::AvalancheDemo /> }.into_any(),
        Demo::DesBlocks => view! { <des::blocks::BlocksDemo /> }.into_any(),
        Demo::DesCrack => view! { <des::crack::CrackDemo /> }.into_any(),
    }
}
