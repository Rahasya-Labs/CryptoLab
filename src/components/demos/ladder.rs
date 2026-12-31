use leptos::prelude::*;

use super::clock::NUMBERS;
use crate::{
    algorithms::number_theory::{Row, inverse, ladder},
    components::{
        panel::{ChoiceField, Panel},
        step_player::StepPlayer,
    },
};

fn words(a: u32, rows: &[Row], step: usize) -> String {
    if step == 0 {
        return format!("Begin with 26 and {a}, with t set to 0 and 1.");
    }
    let [above, current, next] = [rows[step - 1], rows[step], rows[step + 1]];
    let times = next.times.unwrap_or_default();
    let mut words = format!(
        "{} fits into {} {times} times, leaving {}. The new t is {} − {times} × ({}) = {}.",
        current.remainder, above.remainder, next.remainder, above.t, current.t, next.t
    );
    if step + 2 == rows.len() {
        words += &match inverse(a, 26) {
            Some(found) => format!(
                " The remainder reached 1 with t = {}, which is {found} mod 26. So {found} undoes {a}.",
                current.t
            ),
            None => format!(
                " The last remainder above 0 is {}, not 1, so nothing undoes {a}.",
                current.remainder
            ),
        };
    }
    words
}

/// The extended Euclidean algorithm, one row at a time.
#[component]
pub fn LadderDemo() -> impl IntoView {
    let a = RwSignal::new(11_u8);
    let step = RwSignal::new(0_usize);
    let rows = move || ladder(a.get().into(), 26);
    let last = Signal::derive(move || rows().len() - 2);
    Effect::new(move |_| {
        a.track();
        step.set(0);
    });
    let shown = move || {
        rows()
            .into_iter()
            .take(step.get() + 2)
            .enumerate()
            .map(|(index, row)| {
                let newest = step.get() > 0 && index == step.get() + 1;
                view! {
                    <tr class:maths-newest=newest>
                        <td>{row.times}</td>
                        <td>{row.remainder}</td>
                        <td>{row.t}</td>
                    </tr>
                }
            })
            .collect_view()
    };

    view! {
        <Panel id="ladder" title="Try it: find the number that undoes a">
            <ChoiceField id="ladder-a" label="a" choices=&NUMBERS value=a />
            <table class="facts maths-ladder">
                <thead>
                    <tr>
                        <th scope="col">"Times it fits"</th>
                        <th scope="col">"Remainder"</th>
                        <th scope="col">"t"</th>
                    </tr>
                </thead>
                <tbody>{shown}</tbody>
            </table>
            <p class="maths-words">{move || words(a.get().into(), &rows(), step.get())}</p>
            <StepPlayer step last />
        </Panel>
    }
}
