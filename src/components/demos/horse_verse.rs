use leptos::prelude::*;

use crate::{
    algorithms::transposition::{KNIGHT_TOUR, VERSE},
    components::{panel::Panel, step_player::StepPlayer},
};

/// One square of the picture, in its own units.
const SQUARE: usize = 40;

/// The middle of a square.
fn centre(square: usize) -> (i32, i32) {
    let middle = |place: usize| (place * SQUARE + SQUARE / 2) as i32;
    (middle(square % 8), middle(square / 8))
}

/// One curved move, drawn from its own starting point so that it can grow from there.
fn curve(from: usize, to: usize) -> String {
    let ((x, y), (to_x, to_y)) = (centre(from), centre(to));
    let (across, down) = (to_x - x, to_y - y);
    // Pull the middle to one side, as a kolam line bends round a dot.
    let (pull_x, pull_y) = (across / 2 - down / 5, down / 2 + across / 5);
    format!("M0 0Q{pull_x} {pull_y} {across} {down}")
}

/// The second verse in four lines, with a dot for each syllable still to come.
fn second_verse(step: usize) -> [String; 4] {
    std::array::from_fn(|line| {
        let syllables = KNIGHT_TOUR.iter().enumerate().skip(8 * line).take(8);
        let syllables: Vec<&str> = syllables
            .map(|(place, &square)| if place <= step { VERSE[square] } else { "·" })
            .collect();
        syllables.join(" ")
    })
}

/// A verse whose syllables, read by the moves of a chess horse, give the next verse.
#[component]
pub fn HorseVerseDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let squares = (0..32)
        .map(|square| {
            let (x, y) = centre(square);
            let turn = KNIGHT_TOUR.iter().position(|&visited| visited == square);
            let state = move || match turn.map(|turn| turn.cmp(&step.get())) {
                Some(std::cmp::Ordering::Equal) => "verse-square verse-here",
                Some(std::cmp::Ordering::Less) => "verse-square verse-read",
                _ => "verse-square",
            };
            view! {
                <g class=state>
                    <circle cx=x cy=y r="17" />
                    <text x=x y=y + 4>
                        {VERSE[square]}
                    </text>
                </g>
            }
        })
        .collect_view();
    let path = KNIGHT_TOUR
        .windows(2)
        .enumerate()
        .map(|(place, ends)| {
            let (x, y) = centre(ends[0]);
            view! {
                <g transform=format!("translate({x} {y})")>
                    <path
                        class="verse-line"
                        class:verse-drawn=move || place < step.get()
                        d=curve(ends[0], ends[1])
                    />
                </g>
            }
        })
        .collect_view();
    let label = move || {
        let step = step.get();
        let square = KNIGHT_TOUR[step];
        format!(
            "The first verse in four rows of eight syllables. The horse is on row {}, syllable {}: {}.",
            square / 8 + 1,
            square % 8 + 1,
            VERSE[square]
        )
    };
    let lines = move || {
        second_verse(step.get())
            .map(|line| view! { <span>{line}</span> })
            .collect_view()
    };

    view! {
        <Panel id="horse-verse" title="Watch: one verse inside another">
            <p class="demo-status">
                "Read across the rows for the first verse. Follow the horse for the second."
            </p>
            <svg
                class="verse-board"
                viewBox=format!("0 0 {} {}", 8 * SQUARE, 4 * SQUARE)
                role="img"
                aria-label=label
            >
                {path}
                {squares}
            </svg>
            <StepPlayer step last=KNIGHT_TOUR.len() - 1 />
            <p class="demo-label" id="horse-verse-result">
                "The second verse"
            </p>
            <p class="verse-lines" aria-labelledby="horse-verse-result">
                {lines}
            </p>
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_verse_grows_one_syllable_at_a_time() {
        assert_eq!(second_verse(0)[0], "sthi · · · · · · ·");
        assert_eq!(second_verse(1)[0], "sthi tā · · · · · ·");
        assert_eq!(second_verse(31)[3], "sā dhyā tā pa ka rā sa rā");
    }
}
