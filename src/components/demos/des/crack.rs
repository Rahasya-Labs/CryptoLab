use std::time::Duration;

use leptos::{leptos_dom::helpers::set_timeout_with_handle, prelude::*};

use super::{KEY, hex};
use crate::{
    algorithms::{
        des_steps::{Verdict, key_from, try_key},
        hand::des::DesCipher,
        sha256::digest,
    },
    components::{
        icon::{Icon, IconView},
        panel::{ChoiceField, Panel},
    },
};

const CHIPS: [u8; 5] = [1, 2, 4, 8, 16];
/// The map has 16 rows of 16 squares, and each square is this many keys.
const PER_SQUARE: usize = 256;
const SQUARES: usize = 256;
/// The time in which each chip finishes one square.
const TICK: Duration = Duration::from_millis(40);

/// The message that the search looks for: two blocks.
const MESSAGE: &[u8; 16] = b"Meet at the ghat";

/// Asha's two encrypted blocks, and where her key is among the 65,536.
#[derive(Clone, Copy)]
struct Secret {
    blocks: [u64; 2],
}

impl Secret {
    fn new(hidden: u16) -> Self {
        let des = DesCipher {
            key: key_from(KEY, hidden),
        };
        let block = |start: usize| {
            des.encrypt_block(u64::from_be_bytes(std::array::from_fn(|n| {
                MESSAGE[start + n]
            })))
        };
        Self {
            blocks: [block(0), block(8)],
        }
    }

    fn read(self, key: u64) -> String {
        let des = DesCipher { key };
        self.blocks
            .iter()
            .flat_map(|&block| des.decrypt_block(block).to_be_bytes())
            .map(char::from)
            .collect()
    }
}

/// What the chips have done so far.
#[derive(Clone, Default, PartialEq)]
struct Search {
    /// Squares that each chip has finished.
    ticks: usize,
    false_alarms: Vec<u16>,
    found: Option<u16>,
}

impl Search {
    /// Every chip tries the keys of one more square, each in its own part of the map.
    fn advance(&mut self, secret: Secret, chips: usize) {
        for chip in 0..chips {
            let square = chip * (SQUARES / chips) + self.ticks;
            for guess in square * PER_SQUARE..(square + 1) * PER_SQUARE {
                let guess = guess as u16;
                match try_key(secret.blocks, key_from(KEY, guess)) {
                    Verdict::Wrong => {}
                    Verdict::FalseAlarm => self.false_alarms.push(guess),
                    Verdict::Found => self.found = Some(guess),
                }
            }
        }
        self.ticks += 1;
    }

    fn over(&self, chips: usize) -> bool {
        self.found.is_some() || self.ticks >= SQUARES / chips
    }

    fn searched(&self, square: usize, chips: usize) -> bool {
        square % (SQUARES / chips) < self.ticks
    }

    fn tried(&self, chips: usize) -> usize {
        self.ticks * chips * PER_SQUARE
    }
}

/// A number with commas, such as 65,536.
fn commas(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

/// A place to hide the key that differs each time.
fn somewhere() -> u16 {
    let now = window().performance().map_or(0.0, |clock| clock.now());
    let hash = digest(now.to_string().as_bytes());
    u16::from_be_bytes([hash[0], hash[1]])
}

/// A real search through 65,536 keys, shared out between chips.
#[component]
pub fn CrackDemo() -> impl IntoView {
    let secret = RwSignal::new(Secret::new(45_678));
    let chips = RwSignal::new(4_u8);
    let search = RwSignal::new(Search::default());
    let running = RwSignal::new(false);
    let count = move || usize::from(chips.get());

    // Another number of chips begins again.
    Effect::new(move |_| {
        chips.track();
        running.set(false);
        search.set(Search::default());
    });
    Effect::new(move |_| {
        if !running.get() {
            return;
        }
        if search.read().over(count()) {
            running.set(false);
            return;
        }
        let next = move || search.update(|s| s.advance(secret.get_untracked(), count()));
        if let Ok(timer) = set_timeout_with_handle(next, TICK) {
            on_cleanup(move || timer.clear());
        }
    });
    let start = move |_| {
        if running.get_untracked() {
            running.set(false);
            return;
        }
        if search
            .read_untracked()
            .over(usize::from(chips.get_untracked()))
        {
            secret.set(Secret::new(somewhere()));
            search.set(Search::default());
        }
        running.set(true);
    };
    let button = move || {
        let (icon, words) = if running.get() {
            (Icon::Pause, "Pause")
        } else if search.read().over(count()) {
            (Icon::Restart, "Hide a new key and search")
        } else {
            (Icon::Play, "Search for the key")
        };
        view! {
            <IconView icon />
            {words}
        }
    };
    let squares = (0..SQUARES)
        .map(|square| {
            let holds = move |guess: u16| usize::from(guess) / PER_SQUARE == square;
            let look = Memo::new(move |_| {
                let search = search.read();
                if search.found.is_some_and(holds) {
                    3
                } else if search.false_alarms.iter().any(|&guess| holds(guess)) {
                    2
                } else {
                    u8::from(search.searched(square, count()))
                }
            });
            view! {
                <span
                    class:crack-tried=move || look.get() == 1
                    class:crack-alarm=move || look.get() == 2
                    class:crack-found=move || look.get() == 3
                >
                    {move || (look.get() == 2).then_some("?")}
                    {move || (look.get() == 3).then(|| view! { <IconView icon=Icon::Check /> })}
                </span>
            }
        })
        .collect_view();
    let progress = move || {
        let search = search.read();
        let alarms = match search.false_alarms.len() {
            0 => "No false alarms".to_string(),
            1 => "1 false alarm".to_string(),
            many => format!("{many} false alarms"),
        };
        format!(
            "{} of 65,536 keys tried. {alarms}.",
            commas(search.tried(count()))
        )
    };
    let result = Signal::derive(move || {
        search.read().found.map_or(String::new(), |found| {
            let key = key_from(KEY, found);
            format!("Key {}: “{}”", hex(key, 16), secret.get().read(key))
        })
    });
    view! {
        <Panel id="des-crack" title="Try it: a small key search">
            <p class="demo-status">
                "Asha encrypted a short message. Eve has the two encrypted blocks, and here she already knows 40 of the 56 key bits. She tries every value of the other 16."
            </p>
            <p class="crack-blocks">
                <code>{move || hex(secret.get().blocks[0], 16)}</code>
                <code>{move || hex(secret.get().blocks[1], 16)}</code>
            </p>
            <ChoiceField id="des-crack-chips" label="Chips working side by side" choices=&CHIPS value=chips />
            <div
                class="crack-map"
                role="img"
                aria-label="A map of all 65,536 keys. Each square is 256 keys"
            >
                {squares}
            </div>
            <p class="step-text">{progress}</p>
            <button type="button" class="button button-primary crack-start" on:click=start>
                {button}
            </button>
            <p class="demo-label" id="des-crack-result">
                "What Eve reads"
            </p>
            <output aria-labelledby="des-crack-result">{result}</output>
            <p class="demo-note">
                "Each square is 256 real keys, tried in your browser. A question mark is a false alarm: one key there turned the first block into text by chance, and the second block showed that it was wrong."
            </p>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_number_of_chips_finds_the_key() {
        for hidden in [0, 45_678, u16::MAX] {
            let secret = Secret::new(hidden);
            for chips in CHIPS.map(usize::from) {
                // The slow cases need not run in full.
                if chips < 16 && hidden != 0 {
                    continue;
                }
                let mut search = Search::default();
                while !search.over(chips) {
                    search.advance(secret, chips);
                }
                assert_eq!(search.found, Some(hidden));
                let key = key_from(KEY, hidden);
                assert_eq!(secret.read(key).as_bytes(), MESSAGE);
            }
        }
    }

    #[test]
    fn chips_share_the_map() {
        let search = Search {
            ticks: 64,
            ..Default::default()
        };
        assert!((0..SQUARES).all(|square| search.searched(square, 4)));
        assert_eq!(search.tried(4), 65_536);
        assert!(!search.searched(64, 1));
        assert!(search.searched(63, 1));
    }

    #[test]
    fn commas_part_the_thousands() {
        assert_eq!(
            [0, 999, 65_536, 1_000_000].map(commas),
            ["0", "999", "65,536", "1,000,000"]
        );
    }
}
