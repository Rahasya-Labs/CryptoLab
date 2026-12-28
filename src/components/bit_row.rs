use leptos::prelude::*;

/// The bit of `byte` at `position`, counting from the left.
fn bit(byte: u8, position: u8) -> bool {
    byte & (0x80 >> position) != 0
}

/// One byte as eight squares. With `on_flip`, each square is a button that flips its bit.
#[component]
pub fn BitRow(
    label: &'static str,
    #[prop(into)] value: Signal<u8>,
    #[prop(optional)] on_flip: Option<RwSignal<u8>>,
) -> impl IntoView {
    let digit = move |position| if bit(value.get(), position) { "1" } else { "0" };
    let bits = (0..8)
        .map(|position| match on_flip {
            Some(target) => view! {
                <button
                    type="button"
                    class="bit"
                    aria-label=format!("{label}, bit {}", position + 1)
                    aria-pressed=move || bit(value.get(), position).to_string()
                    on:click=move |_| target.update(|byte| *byte ^= 0x80 >> position)
                >
                    {move || digit(position)}
                </button>
            }
            .into_any(),
            None => view! {
                <span class="bit" class:bit-set=move || bit(value.get(), position)>
                    {move || digit(position)}
                </span>
            }
            .into_any(),
        })
        .collect_view();

    view! {
        <div class="bit-row" role="group" aria-label=label>
            <p>
                <span>{label}</span>
                <code>{move || format!("{:02x}", value.get())}</code>
            </p>
            <div class="bits">{bits}</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_read_from_left_to_right() {
        let bits: Vec<bool> = (0..8).map(|position| bit(0b1000_0001, position)).collect();
        assert_eq!(bits, [true, false, false, false, false, false, false, true]);
    }
}
