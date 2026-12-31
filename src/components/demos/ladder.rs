use leptos::prelude::*;

use super::clock::NUMBERS;
use crate::{
    algorithms::number_theory::{Row, inverse, ladder, signed},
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
        "{} ÷ {} is {times}, leaving {}. The new t is {} − {times} × {} = {}.",
        above.remainder,
        current.remainder,
        next.remainder,
        signed(above.t),
        if current.t < 0 {
            format!("({})", signed(current.t))
        } else {
            current.t.to_string()
        },
        signed(next.t)
    );
    if step + 2 == rows.len() {
        words += &match inverse(a, 26) {
            Some(found) if current.t < 0 => format!(
                " Nothing is left, so stop. The marked row has remainder 1 and t = {0}. {0} + 26 = {found}, so {found} undoes {a}.",
                signed(current.t)
            ),
            Some(found) => format!(
                " Nothing is left, so stop. The marked row has remainder 1 and t = {found}, so {found} undoes {a}."
            ),
            None => format!(
                " Nothing is left, so stop. The marked row has remainder {}, not 1, so nothing undoes {a}.",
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
        let rows = rows();
        // The last step marks the row that holds the answer, not the one with remainder 0.
        let marked = step.get() + usize::from(step.get() + 2 < rows.len());
        rows.into_iter()
            .take(step.get() + 2)
            .enumerate()
            .map(|(index, row)| {
                let newest = step.get() > 0 && index == marked;
                view! {
                    <tr class:maths-newest=newest>
                        <td>{row.times}</td>
                        <td>{row.remainder}</td>
                        <td>{signed(row.t)}</td>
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_step_names_the_answer() {
        let said = |a| {
            let rows = ladder(a, 26);
            words(a, &rows, rows.len() - 2)
        };
        assert!(said(11).starts_with("3 ÷ 1 is 3, leaving 0. The new t is 5 − 3 × (−7) = 26."));
        assert!(said(11).ends_with("t = −7. −7 + 26 = 19, so 19 undoes 11."));
        assert!(said(9).ends_with("t = 3, so 3 undoes 9."));
        assert!(said(4).ends_with("remainder 2, not 1, so nothing undoes 4."));
    }
}
