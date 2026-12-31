use std::f64::consts::TAU;

use leptos::prelude::*;

use crate::{
    algorithms::number_theory::{gcd, jumps},
    components::{
        panel::{ChoiceField, Panel},
        step_player::StepPlayer,
    },
};

/// The values of `a` a reader can try.
pub const NUMBERS: [u8; 25] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
];

fn letter(number: u32) -> char {
    char::from(b'A' + number as u8)
}

/// Where letter `number` sits, `radius` from the middle of the picture.
fn place(number: u32, radius: f64) -> (f64, f64) {
    let angle = f64::from(number) / 26.0 * TAU;
    (220.0 + radius * angle.sin(), 220.0 - radius * angle.cos())
}

fn words(a: u32, step: usize) -> String {
    if step == 0 {
        return format!("Start at A, which is number 0. Each step jumps {a} places.");
    }
    let total = step as u32 * a;
    let now = total % 26;
    let reached = 26 / gcd(26, a);
    let mut words = format!("Jump {step}: {a} × {step} = {total}");
    if total >= 26 {
        words += &format!(", and {total} mod 26 = {now}");
    }
    words += ". ";
    // The 26th jump only comes back to the start.
    if step < 26 {
        words += &format!("So {} becomes {}.", letter(step as u32), letter(now));
    }
    if now == 1 {
        words += &format!(" We landed on number 1, so {step} undoes {a}.");
    }
    if step as u32 == reached {
        words += &if reached == 26 {
            format!("Back at A. Every letter was reached, so {a} can be used as a key.")
        } else {
            format!(" Back at A after only {reached} letters, so {a} cannot be used.")
        };
    }
    words
}

/// Jumps of `a` places round the alphabet.
#[component]
pub fn ClockDemo() -> impl IntoView {
    let a = RwSignal::new(5_u8);
    let step = RwSignal::new(0_usize);
    let path = Memo::new(move |_| jumps(a.get().into(), 26));
    let last = Signal::derive(move || path.read().len() - 1);
    Effect::new(move |_| {
        a.track();
        step.set(0);
    });
    let lines = move || {
        path.read()
            .windows(2)
            .take(step.get())
            .enumerate()
            .map(|(index, ends)| {
                let ((x1, y1), (x2, y2)) = (place(ends[0], 160.0), place(ends[1], 160.0));
                let newest = index + 1 == step.get();
                view! { <line class="maths-jump" class:maths-newest=newest x1=x1 y1=y1 x2=x2 y2=y2 /> }
            })
            .collect_view()
    };
    let letters = (0..26)
        .map(|number| {
            let (x, y) = place(number, 184.0);
            let (number_x, number_y) = place(number, 210.0);
            let reached = move || {
                path.read()
                    .iter()
                    .take(step.get() + 1)
                    .any(|&n| n == number)
            };
            view! {
                <g class:maths-on=reached>
                    <rect x=x - 13.0 y=y - 13.0 width="26" height="26" />
                    <text x=x y=y + 6.0>
                        {letter(number).to_string()}
                    </text>
                </g>
                <text class="maths-small" x=number_x y=number_y + 4.0>
                    {number}
                </text>
            }
        })
        .collect_view();
    let said = move || words(a.get().into(), step.get());

    view! {
        <Panel id="clock" title="Try it: jump round the alphabet">
            <ChoiceField id="clock-a" label="a" choices=&NUMBERS value=a />
            <svg class="maths-picture maths-clock" viewBox="-6 -6 452 452" role="img" aria-label=said>
                {lines}
                {letters}
            </svg>
            <p class="maths-words">{said}</p>
            <StepPlayer step last />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_jump_says_which_letter_it_stands_for() {
        assert_eq!(words(5, 1), "Jump 1: 5 × 1 = 5. So B becomes F.");
        assert_eq!(
            words(5, 6),
            "Jump 6: 5 × 6 = 30, and 30 mod 26 = 4. So G becomes E."
        );
        assert!(
            words(5, 26)
                .ends_with("= 0. Back at A. Every letter was reached, so 5 can be used as a key.")
        );
        assert_eq!(
            words(13, 2),
            "Jump 2: 13 × 2 = 26, and 26 mod 26 = 0. So C becomes A. Back at A after only 2 letters, so 13 cannot be used."
        );
    }
}
