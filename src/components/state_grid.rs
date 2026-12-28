use leptos::prelude::*;

/// The 4 by 4 AES state, whose rows can slide.
///
/// `shifts` says how many places each row has moved to the left. Bytes that leave on
/// the left come back on the right. Each byte keeps the colour of its first column.
#[component]
pub fn StateGrid(state: [[u8; 4]; 4], #[prop(into)] shifts: Signal<[usize; 4]>) -> impl IntoView {
    let label = move || {
        let mut rows = state;
        for (row, shift) in rows.iter_mut().zip(shifts.get()) {
            row.rotate_left(shift % 4);
        }
        describe(&rows)
    };
    let rows = state
        .into_iter()
        .enumerate()
        .map(|(row, bytes)| {
            // The row is drawn twice, and a window shows four bytes of the eight.
            let cells = (0..8)
                .map(|cell| {
                    view! {
                        <span class=format!("column-{}", cell % 4)>
                            {format!("{:02x}", bytes[cell % 4])}
                        </span>
                    }
                })
                .collect_view();
            let position = move || {
                format!(
                    "transform: translateX(calc(-100% * {} / 8))",
                    shifts.get()[row]
                )
            };
            view! {
                <div class="state-row">
                    <div class="state-strip" style=position>
                        {cells}
                    </div>
                </div>
            }
        })
        .collect_view();

    view! {
        <div class="state-grid" role="img" aria-label=label>
            {rows}
        </div>
    }
}

/// The state in words, for screen readers.
fn describe(state: &[[u8; 4]; 4]) -> String {
    let rows: Vec<String> = state
        .iter()
        .enumerate()
        .map(|(row, bytes)| {
            let bytes = bytes.map(|byte| format!("{byte:02x}")).join(" ");
            format!("Row {}: {bytes}", row + 1)
        })
        .collect();
    rows.join(". ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_description_reads_row_by_row() {
        let mut state = [[0; 4]; 4];
        state[1] = [0x0a, 0xbf, 1, 2];
        assert!(describe(&state).contains("Row 2: 0a bf 01 02. Row 3: 00"));
    }
}
