use leptos::prelude::*;

use super::{KEY, hex};
use crate::{
    algorithms::hand::{base::Cipher, des::DesCipher},
    components::panel::{Panel, TextField},
};

/// The most blocks shown.
const SHOWN: usize = 12;

/// Each encrypted block, with the number of the first block that is the same, if any.
fn blocks(message: &str) -> Vec<(u64, Option<usize>)> {
    let secret = DesCipher { key: KEY }.encrypt(message);
    let values: Vec<u64> = secret
        .as_bytes()
        .chunks(16)
        .take(SHOWN)
        .map(|digits| {
            digits.iter().fold(0, |value, &digit| {
                let digit = char::from(digit)
                    .to_digit(16)
                    .expect("the cipher gives hex");
                (value << 4) | u64::from(digit)
            })
        })
        .collect();
    values
        .iter()
        .enumerate()
        .map(|(place, value)| {
            let first = values.iter().position(|other| other == value);
            (*value, first.filter(|&first| first < place))
        })
        .collect()
}

/// Shows that equal blocks stay equal when each is encrypted on its own.
#[component]
pub fn BlocksDemo() -> impl IntoView {
    let message = RwSignal::new("PAY 100 PAY 900 PAY 100 PAY 100 ".to_string());
    let list = move || {
        let message = message.read();
        let bytes = message.as_bytes();
        blocks(&message)
            .into_iter()
            .enumerate()
            .map(|(place, (value, first))| {
                let start = (8 * place).min(bytes.len());
                let end = (start + 8).min(bytes.len());
                let plain = String::from_utf8_lossy(&bytes[start..end]).into_owned();
                let plain = if plain.is_empty() {
                    "(only padding)".to_string()
                } else {
                    plain
                };
                view! {
                    <li class:block-same=first.is_some()>
                        <span>{plain}</span>
                        <code>{hex(value, 16)}</code>
                        <small>{first.map(|first| format!("Same as block {}", first + 1))}</small>
                    </li>
                }
            })
            .collect_view()
    };
    view! {
        <Panel id="des-blocks" title="Equal blocks stay equal">
            <TextField id="des-blocks-message" label="Message" value=message />
            <ol class="des-blocks" aria-label="The blocks, before and after">
                {list}
            </ol>
            <p class="demo-note">
                {format!(
                    "Eight bytes to a block, and up to {SHOWN} blocks shown. An English letter takes one byte. Others, such as न, take three, so a block may cut them in two.",
                )}
            </p>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeats_are_found() {
        let same: Vec<_> = blocks("PAY 100 PAY 900 PAY 100 PAY 100 ")
            .iter()
            .map(|block| block.1)
            .collect();
        assert_eq!(same, [None, None, Some(0), Some(0), None]);
        assert_eq!(blocks("").len(), 1);
        assert_eq!(blocks(&"a".repeat(5000)).len(), SHOWN);
    }
}
