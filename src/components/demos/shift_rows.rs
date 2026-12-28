use leptos::prelude::*;

use crate::components::{panel::Panel, state_grid::StateGrid, step_player::StepPlayer};

/// FIPS 197, Appendix B, round 1: the state just before ShiftRows.
const STATE: [[u8; 4]; 4] = [
    [0xd4, 0xe0, 0xb8, 0x1e],
    [0x27, 0xbf, 0xb4, 0x41],
    [0x11, 0x98, 0x5d, 0x52],
    [0xae, 0xf1, 0xe5, 0x30],
];

const STEPS: [&str; 4] = [
    "The state before this step. Each column has one colour. The first row will not move.",
    "The second row moves one place left. The byte that leaves on the left returns on the right.",
    "The third row moves two places left.",
    "The fourth row moves three places left. Now every column holds one byte from each of the old columns.",
];

/// How far each row has moved once `step` rows are done.
fn shifts_after(step: usize) -> [usize; 4] {
    std::array::from_fn(|row| if row <= step { row } else { 0 })
}

/// The ShiftRows step of AES, one row at a time.
#[component]
pub fn ShiftRowsDemo() -> impl IntoView {
    let step = RwSignal::new(0_usize);

    view! {
        <Panel id="shift-rows" title="Watch: ShiftRows in AES">
            <p class="demo-status">"The numbers come from the worked example in the AES standard."</p>
            <StateGrid state=STATE shifts=Signal::derive(move || shifts_after(step.get())) />
            <p class="step-text">{move || STEPS[step.get()]}</p>
            <StepPlayer step last=STEPS.len() - 1 />
        </Panel>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::aes::shift_rows;

    #[test]
    fn the_last_step_is_the_real_shift_rows() {
        let mut state = STATE;
        for (row, shift) in state.iter_mut().zip(shifts_after(3)) {
            row.rotate_left(shift);
        }
        assert_eq!(state, shift_rows(&STATE));
    }
}
