//! Controls for anything that happens in steps.

use std::time::Duration;

use leptos::{leptos_dom::helpers::set_timeout_with_handle, prelude::*};

use crate::components::icon::{Icon, IconView};

const SPEEDS: [(&str, u64); 3] = [("Slow", 2400), ("Normal", 1400), ("Fast", 700)];

/// The step after `step`, or `None` at the end.
fn advance(step: usize, last: usize) -> Option<usize> {
    (step < last).then_some(step + 1)
}

/// Where playing begins: here, or at the start if everything has been shown.
fn play_from(step: usize, last: usize) -> usize {
    if step >= last { 0 } else { step }
}

/// Lets the reader walk through steps `0..=last`, by hand or by playing them.
///
/// It only changes `step`. The picture beside it decides what each step looks like.
#[component]
pub fn StepPlayer(step: RwSignal<usize>, #[prop(into)] last: Signal<usize>) -> impl IntoView {
    let playing = RwSignal::new(false);
    let pause_between = RwSignal::new(SPEEDS[1].1);

    Effect::new(move |_| {
        if !playing.get() {
            return;
        }
        let Some(next) = advance(step.get(), last.get()) else {
            playing.set(false);
            return;
        };
        let pause = Duration::from_millis(pause_between.get());
        if let Ok(timer) = set_timeout_with_handle(move || step.set(next), pause) {
            on_cleanup(move || timer.clear());
        }
    });

    let go = move |to: Option<usize>| {
        playing.set(false);
        if let Some(to) = to {
            step.set(to);
        }
    };
    let toggle = move |_| {
        if playing.get_untracked() {
            playing.set(false);
            return;
        }
        // Move at once, so that pressing Play is never followed by a wait.
        let (now, last) = (step.get_untracked(), last.get_untracked());
        let start = play_from(now, last);
        step.set(if start == now {
            advance(now, last).unwrap_or(now)
        } else {
            start
        });
        playing.set(true);
    };
    let at_start = move || step.get() == 0;
    let at_end = move || step.get() >= last.get();

    // `aria-disabled` rather than `disabled`: a disabled button would lose keyboard focus.
    view! {
        <div class="step-player" role="group" aria-label="Steps">
            <button
                type="button"
                class="icon-button"
                aria-label="Back to the start"
                aria-disabled=move || at_start().to_string()
                on:click=move |_| go(Some(0))
            >
                <IconView icon=Icon::Restart />
            </button>
            <button
                type="button"
                class="icon-button"
                aria-label="Previous step"
                aria-disabled=move || at_start().to_string()
                on:click=move |_| go(step.get_untracked().checked_sub(1))
            >
                <IconView icon=Icon::ArrowLeft />
            </button>
            <button type="button" class="button button-primary" on:click=toggle>
                {move || {
                    let icon = if playing.get() { Icon::Pause } else { Icon::Play };
                    view! { <IconView icon /> }
                }}
                <span class="play-label">{move || if playing.get() { "Pause" } else { "Play" }}</span>
            </button>
            <button
                type="button"
                class="icon-button"
                aria-label="Next step"
                aria-disabled=move || at_end().to_string()
                on:click=move |_| go(advance(step.get_untracked(), last.get_untracked()))
            >
                <IconView icon=Icon::ArrowRight />
            </button>
            // Quiet while playing, so a screen reader is not flooded.
            <p class="step-count" aria-live=move || if playing.get() { "off" } else { "polite" }>
                {move || format!("Step {} of {}", step.get(), last.get())}
            </p>
            <label class="step-speed">
                "Speed "
                <select on:change:target=move |ev| {
                    if let Ok(value) = ev.target().value().parse() {
                        pause_between.set(value);
                    }
                }>
                    {SPEEDS
                        .map(|(name, pause)| {
                            view! {
                                <option value=pause.to_string() selected=pause == SPEEDS[1].1>
                                    {name}
                                </option>
                            }
                        })
                        .collect_view()}
                </select>
            </label>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stay_inside_the_range() {
        assert_eq!(advance(0, 3), Some(1));
        assert_eq!(advance(3, 3), None);
    }

    #[test]
    fn play_at_the_end_starts_again() {
        assert_eq!(play_from(3, 3), 0);
        assert_eq!(play_from(1, 3), 1);
    }
}
