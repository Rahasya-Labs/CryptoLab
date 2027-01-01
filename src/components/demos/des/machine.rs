use leptos::prelude::*;

use super::{KEY, TEXT, hex};
use crate::{
    algorithms::{
        des_steps::halves,
        hand::des::{DesCipher, feistel, round_keys},
    },
    components::{
        panel::{Panel, WordField, block_from},
        step_player::StepPlayer,
    },
};

/// Message, first shuffle, 16 rounds, swap, last shuffle.
const LAST: usize = 19;

/// The top of the line for each step, in the units of the drawing.
fn top(step: usize) -> usize {
    match step {
        0 => 4,
        1 => 38,
        2..=17 => 76 + 28 * (step - 2),
        18 => 528,
        _ => 562,
    }
}

fn name(step: usize) -> String {
    match step {
        0 => "Message".into(),
        1 => "First shuffle".into(),
        2..=17 => format!("Round {}", step - 1),
        18 => "Swap".into(),
        _ => "Last shuffle".into(),
    }
}

/// What the chosen part does, as a list of names and values.
fn facts(step: usize, block: u64) -> Vec<(&'static str, String)> {
    let all = halves(block, KEY);
    match step {
        0 => vec![("Block", hex(block, 16)), ("Key", hex(KEY, 16))],
        1 => vec![("Left", hex(all[0].0, 8)), ("Right", hex(all[0].1, 8))],
        2..=17 => {
            let round = step - 1;
            let (left, right) = all[round - 1];
            let key = round_keys(KEY)[round - 1];
            vec![
                ("Left comes in", hex(left, 8)),
                ("Right comes in", hex(right, 8)),
                ("Round key", hex(key, 12)),
                ("Right, mixed", hex(feistel(right, key), 8)),
                ("New left", hex(all[round].0, 8)),
                ("New right", hex(all[round].1, 8)),
            ]
        }
        18 => vec![("Left", hex(all[16].1, 8)), ("Right", hex(all[16].0, 8))],
        _ => vec![(
            "Encrypted block",
            hex(DesCipher { key: KEY }.encrypt_block(block), 16),
        )],
    }
}

fn explain(step: usize) -> &'static str {
    match step {
        0 => "One block of 8 letters waits at the top, and the key waits beside it.",
        1 => "The bits are shuffled and cut into two halves.",
        2..=17 => {
            "The right half is mixed with the round key and joined to the left half. Then the halves cross over."
        }
        18 => {
            "One more swap. It lets the same machine decrypt: put the result in at the top, and use the round keys from 16 back to 1."
        }
        _ => "The last shuffle undoes the first one, and the block is done.",
    }
}

fn first_block(text: &str) -> u64 {
    let bytes = block_from(text);
    u64::from_be_bytes(std::array::from_fn(|place| bytes[place]))
}

/// The whole of DES, with the values at every stage.
#[component]
pub fn MachineDemo() -> impl IntoView {
    let message = RwSignal::new(String::from_utf8_lossy(TEXT).into_owned());
    let step = RwSignal::new(0_usize);
    let lines = (0..=LAST)
        .map(|stage| {
            let y = top(stage);
            let round = (2..=17).contains(&stage);
            // The halves cross on their way out of a round.
            let cross = round.then(|| {
                view! {
                    <path class="machine-wire" d=format!("M50 {0}L130 {1}M130 {0}L50 {1}", y + 20, y + 28) />
                }
            });
            let key = round.then(|| {
                view! {
                    <path class="machine-wire" d=format!("M170 {0}H216", y + 10) />
                    <rect x="216" y=y width="74" height="20" />
                    <text x="253" y=y + 15>{format!("Key {}", stage - 1)}</text>
                }
            });
            view! {
                <g
                    class="machine-stage"
                    class:machine-here=move || step.get() == stage
                    class:machine-done=move || { step.get() > stage }
                    on:click=move |_| step.set(stage)
                >
                    {cross}
                    {key}
                    <rect x="10" y=y width="160" height="20" />
                    <text x="90" y=y + 15>{name(stage)}</text>
                </g>
            }
        })
        .collect_view();
    // The halves change sides once in every round, and once more at the swap.
    let packet = move |right: bool| {
        move || {
            let step = step.get();
            let crossings = step.saturating_sub(2).min(16);
            let across = (crossings % 2 == 1) != right;
            let x = if across { 156 } else { 14 };
            format!("transform: translate({x}px, {}px)", top(step) + 5)
        }
    };
    let key_packet = move || {
        let step = step.get();
        let round = (2..=17).contains(&step);
        format!(
            "transform: translate({}px, {}px); opacity: {}",
            if round { 188 } else { 248 },
            top(step.clamp(2, 17)) + 5,
            u8::from(round)
        )
    };
    let values = move || {
        facts(step.get(), first_block(&message.read()))
            .into_iter()
            .map(|(name, value)| {
                view! {
                    <div>
                        <dt>{name}</dt>
                        <dd>{value}</dd>
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <Panel id="des-machine" title="The whole machine">
            <WordField id="des-machine-message" label="Message, 8 letters" most=8 value=message />
            <div class="machine">
                <svg
                    class="machine-plan"
                    viewBox="0 0 300 586"
                    role="img"
                    aria-label="The stages of DES from top to bottom: message, first shuffle, 16 rounds that each take a round key, swap and last shuffle"
                >
                    <path class="machine-wire" d="M50 20V566M130 20V566M253 24V80" />
                    <rect x="216" y="4" width="74" height="20" />
                    <text x="253" y="19">"Key"</text>
                    {lines}
                    <rect class="machine-packet" width="10" height="10" style=packet(false) />
                    <rect class="machine-packet machine-right" width="10" height="10" style=packet(true) />
                    <rect class="machine-packet machine-key" width="10" height="10" style=key_packet />
                </svg>
                <div class="machine-side">
                    <StepPlayer step last=LAST />
                    <h3>{move || name(step.get())}</h3>
                    <dl class="machine-values">{values}</dl>
                    <p class="step-text">{move || explain(step.get())}</p>
                    <p class="demo-note">
                        "You can also press a stage in the drawing. Values are in hex: each digit stands for 4 bits. Signs that need more than one byte are left out."
                    </p>
                </div>
            </div>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::{super::block, *};

    #[test]
    fn stages_go_down_without_touching() {
        for step in 0..LAST {
            assert!(top(step) + 20 < top(step + 1), "{step}");
        }
    }

    #[test]
    fn the_last_stage_is_the_encrypted_block() {
        assert_eq!(first_block("Namaste!"), block());
        assert_eq!(first_block("नमस्ते"), first_block(""));
        let result = DesCipher { key: KEY }.encrypt_block(block());
        assert_eq!(facts(LAST, block())[0].1, hex(result, 16));
        assert_eq!(facts(17, block())[5].1, hex(halves(block(), KEY)[16].1, 8));
    }

    #[test]
    fn every_stage_has_its_name_and_values() {
        assert_eq!(name(0), "Message");
        assert_eq!((name(2), name(17)), ("Round 1".into(), "Round 16".into()));
        assert_eq!(
            (name(18), name(LAST)),
            ("Swap".into(), "Last shuffle".into())
        );
        for step in 0..=LAST {
            let round = (2..=17).contains(&step);
            assert_eq!(facts(step, block()).len() == 6, round, "{step}");
            assert_eq!(
                explain(step).contains("round key and joined"),
                round,
                "{step}"
            );
        }
    }

    /// What leaves one stage is what comes into the next.
    #[test]
    fn values_pass_from_stage_to_stage() {
        let value = |step, place: usize| facts(step, block())[place].1.clone();
        assert_eq!((value(1, 0), value(1, 1)), (value(2, 0), value(2, 1)));
        for step in 2..17 {
            assert_eq!(value(step, 4), value(step + 1, 0), "{step}");
            assert_eq!(value(step, 5), value(step + 1, 1), "{step}");
        }
        assert_eq!((value(18, 0), value(18, 1)), (value(17, 5), value(17, 4)));
    }
}
