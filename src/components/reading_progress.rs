use leptos::prelude::*;

const BLOCKS: u32 = 32;

/// How many blocks are filled after scrolling `top` of `length` pixels.
fn filled(top: f64, length: f64) -> u32 {
    if length <= 0.0 {
        return BLOCKS;
    }
    (top / length * f64::from(BLOCKS))
        .round()
        .clamp(0.0, f64::from(BLOCKS)) as u32
}

/// A row of blocks along the top edge that fills as the reader moves down the page.
#[component]
pub fn ReadingProgress() -> impl IntoView {
    let count = RwSignal::new(0);
    let measure = move || {
        let Some(root) = document().document_element() else {
            return;
        };
        let length = root.scroll_height() - root.client_height();
        let now = filled(root.scroll_top().into(), length.into());
        if now != count.get_untracked() {
            count.set(now);
        }
    };
    let listener = window_event_listener(leptos::ev::scroll, move |_| measure());
    on_cleanup(move || listener.remove());

    view! {
        <div class="reading-progress" aria-hidden="true">
            <span style=move || {
                format!("transform: scaleX(calc({} / {BLOCKS}))", count.get())
            }></span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_fill_with_the_page() {
        assert_eq!(
            [
                filled(0.0, 900.0),
                filled(450.0, 900.0),
                filled(950.0, 900.0)
            ],
            [0, 16, 32]
        );
        assert_eq!(filled(0.0, 0.0), 32);
    }
}
