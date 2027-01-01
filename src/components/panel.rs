//! The frame around every demo, and the fields inside it.

use leptos::prelude::*;

/// A titled frame for something the reader can try. `id` must be unique on the page.
#[component]
pub fn Panel(id: &'static str, title: &'static str, children: Children) -> impl IntoView {
    view! {
        <section class="demo" aria-labelledby=format!("{id}-title")>
            <h2 id=format!("{id}-title")>{title}</h2>
            {children()}
        </section>
    }
}

/// A labelled box for a message. What the reader types stays on the page.
#[component]
pub fn TextField(id: &'static str, label: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! {
        <label for=id>{label}</label>
        <textarea
            id=id
            rows="2"
            prop:value=value
            on:input:target=move |ev| value.set(ev.target().value())
        ></textarea>
    }
}

/// A one-line box for a keyword. Say what counts as a letter when the word has none.
#[component]
pub fn WordField(
    id: &'static str,
    #[prop(into)] label: String,
    value: RwSignal<String>,
    /// The most characters it takes.
    #[prop(default = 12)]
    most: u8,
) -> impl IntoView {
    view! {
        <div class="block-field">
            <label for=id>{label}</label>
            <input
                id=id
                type="text"
                maxlength=most.to_string()
                autocomplete="off"
                spellcheck="false"
                prop:value=value
                on:input:target=move |ev| value.set(ev.target().value())
            />
        </div>
    }
}

/// A slider that always shows its value.
#[component]
pub fn RangeField(
    id: &'static str,
    #[prop(into)] label: String,
    #[prop(optional)] min: u8,
    max: u8,
    value: RwSignal<u8>,
) -> impl IntoView {
    view! {
        <label for=id>{label} ": " <strong>{value}</strong></label>
        <input
            id=id
            type="range"
            min=min.to_string()
            max=max.to_string()
            prop:value=move || value.get().to_string()
            on:input:target=move |ev| {
                if let Ok(new) = ev.target().value().parse() {
                    value.set(new);
                }
            }
        />
    }
}

/// A list to pick one number from, for when only some numbers will do.
#[component]
pub fn ChoiceField(
    id: &'static str,
    #[prop(into)] label: String,
    choices: &'static [u8],
    value: RwSignal<u8>,
) -> impl IntoView {
    let options = choices
        .iter()
        .map(|&choice| {
            view! {
                <option value=choice.to_string() selected=move || value.get() == choice>
                    {choice}
                </option>
            }
        })
        .collect_view();
    view! {
        <label for=id>{label}</label>
        <select
            id=id
            on:change:target=move |ev| {
                if let Ok(new) = ev.target().value().parse() {
                    value.set(new);
                }
            }
        >
            {options}
        </select>
    }
}

/// A labelled result. `inputs` lists the ids of the fields it is worked out from.
#[component]
pub fn ResultField(
    id: &'static str,
    #[prop(into)] label: String,
    inputs: &'static str,
    #[prop(into)] value: Signal<String>,
) -> impl IntoView {
    view! {
        <p class="demo-label" id=id>
            {label}
        </p>
        <output for=inputs aria-labelledby=id>
            {value}
        </output>
    }
}

/// The first 16 letters, digits and signs of `text`, filled up with spaces: one AES block.
pub fn block_from(text: &str) -> [u8; 16] {
    let mut block = [b' '; 16];
    let typed = text.bytes().filter(|byte| (b' '..=b'~').contains(byte));
    for (place, byte) in block.iter_mut().zip(typed) {
        *place = byte;
    }
    block
}

/// A one-line box for a message that fits in a single 16-byte block.
#[component]
pub fn BlockField(id: &'static str, label: &'static str, value: RwSignal<String>) -> impl IntoView {
    let hint = move || {
        (!value.read().is_ascii())
            .then_some("Only English letters, digits and signs fit one byte each, so others are left out here.")
    };
    view! {
        <div class="block-field">
            <label for=id>{label}</label>
            <input
                id=id
                type="text"
                maxlength="16"
                autocomplete="off"
                spellcheck="false"
                prop:value=value
                on:input:target=move |ev| value.set(ev.target().value())
            />
            <p aria-live="polite">{hint}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_always_sixteen_plain_bytes() {
        assert_eq!(&block_from("Namaste"), b"Namaste         ");
        assert_eq!(&block_from("नम hi 🙂"), b" hi             ");
        assert_eq!(&block_from("0123456789abcdefXYZ"), b"0123456789abcdef");
    }
}
