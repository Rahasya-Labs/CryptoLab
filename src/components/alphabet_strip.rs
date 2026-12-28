use leptos::prelude::*;

/// Letters in each half. The two halves sit side by side, or stacked on a phone.
const HALF: u8 = 13;

fn letter(position: u8) -> char {
    char::from(b'A' + position % 26)
}

/// The alphabet, with the shifted alphabet sliding underneath it.
#[component]
pub fn AlphabetStrip(#[prop(into)] key: Signal<u8>) -> impl IntoView {
    let label = move || {
        let key = key.get();
        format!(
            "A becomes {}, and Z becomes {}",
            letter(key),
            letter(25 + key)
        )
    };
    let half = |first: u8| {
        let fixed = (first..first + HALF)
            .map(|position| view! { <span>{letter(position)}</span> })
            .collect_view();
        // Enough letters for every key, seen through a window 13 letters wide.
        let sliding = (first..first + HALF + 25)
            .map(|position| view! { <span>{letter(position)}</span> })
            .collect_view();
        let position = move || {
            // Whole numbers only: formatting fractions would add to the download.
            format!(
                "transform: translateX(calc(-100% * {} / {}))",
                key.get() % 26,
                HALF + 25
            )
        };
        view! {
            <div class="alphabet-half">
                <div class="alphabet-fixed">{fixed}</div>
                <div class="alphabet-window">
                    <div class="alphabet-sliding" style=position>
                        {sliding}
                    </div>
                </div>
            </div>
        }
    };

    view! {
        <div class="alphabet" role="img" aria-label=label>
            {half(0)}
            {half(HALF)}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_wrap_after_z() {
        assert_eq!([letter(0), letter(25), letter(28)], ['A', 'Z', 'C']);
    }
}
