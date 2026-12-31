use leptos::prelude::*;

use super::clock::NUMBERS;
use crate::{
    algorithms::number_theory::{gcd, squares},
    components::{
        panel::{ChoiceField, Panel},
        step_player::StepPlayer,
    },
};

/// The side of one small square in the picture.
const UNIT: u32 = 26;

/// Cuts squares from a 26 by `a` rectangle: Euclid's algorithm as a picture.
#[component]
pub fn SquaresDemo() -> impl IntoView {
    let a = RwSignal::new(11_u8);
    let step = RwSignal::new(0_usize);
    let cut = Memo::new(move |_| {
        squares(26, a.get().into())
            .iter()
            .map(|s| (s.x, s.y, s.side))
            .collect::<Vec<_>>()
    });
    let last = Signal::derive(move || cut.read().len());
    Effect::new(move |_| {
        a.track();
        step.set(0);
    });
    let said = move || {
        let (a, step) = (u32::from(a.get()), step.get());
        let cut = cut.read();
        if step == 0 {
            return format!(
                "A rectangle 26 wide and {a} tall. What is the biggest square that fits?"
            );
        }
        if step < cut.len() {
            let side = cut[step - 1].2;
            return format!("A {side} by {side} square is cut off. Carry on with what is left.");
        }
        let divisor = gcd(26, a);
        let verdict = if divisor == 1 {
            "They are coprime, so a can be used."
        } else {
            "They share a divisor, so a cannot be used."
        };
        format!(
            "The last square is {divisor} by {divisor}, so the greatest common divisor of 26 and {a} is {divisor}. {verdict}"
        )
    };
    let cut_off = move || {
        cut.read()
            .iter()
            .take(step.get())
            .enumerate()
            .map(|(index, &(x, y, side))| {
                let newest = index + 1 == step.get();
                // Small squares have no room for their size.
                let size = (side > 2).then(|| {
                    view! {
                        <text x=(2 * x + side) * UNIT / 2 y=(2 * y + side) * UNIT / 2 + 7>
                            {format!("{side} × {side}")}
                        </text>
                    }
                });
                view! {
                    <g class="maths-cut" class:maths-on=newest>
                        <rect x=x * UNIT + 1 y=y * UNIT + 1 width=side * UNIT - 2 height=side * UNIT - 2 />
                        {size}
                    </g>
                }
            })
            .collect_view()
    };
    let height = move || u32::from(a.get()) * UNIT;

    view! {
        <Panel id="squares" title="Try it: cut squares">
            <ChoiceField id="squares-a" label="a" choices=&NUMBERS value=a />
            <svg
                class="maths-picture maths-squares"
                viewBox=move || format!("-2 -2 {} {}", 26 * UNIT + 4, height() + 4)
                role="img"
                aria-label=said
            >
                <rect class="maths-whole" width=26 * UNIT height=height />
                {cut_off}
            </svg>
            <p class="maths-words">{said}</p>
            <StepPlayer step last />
        </Panel>
    }
}
