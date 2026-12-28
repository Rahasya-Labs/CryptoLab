use std::f64::consts::TAU;

use leptos::{ev::PointerEvent, prelude::*, wasm_bindgen::JsCast};

/// The number of turns nearest to `turn` that puts the wheel at `key`,
/// so that going from 25 to 0 moves one place and not all the way round.
fn nearest_turn(turn: i32, key: u8) -> i32 {
    let ahead = (-i32::from(key) - turn).rem_euclid(26);
    turn + if ahead > 13 { ahead - 26 } else { ahead }
}

/// Where the pointer is around the wheel, in letters clockwise from the top.
fn pointer_place(event: &PointerEvent) -> Option<i32> {
    let wheel = event
        .target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest(".cipher-wheel")
        .ok()??
        .get_bounding_client_rect();
    let x = f64::from(event.client_x()) - wheel.left() - wheel.width() / 2.0;
    let y = f64::from(event.client_y()) - wheel.top() - wheel.height() / 2.0;
    Some((x.atan2(-y) * 26.0 / TAU).round() as i32)
}

/// Two rings of letters. Drag the inner ring to change the key of a shift cipher.
/// Put a `RangeField` with the same key beside it, for keyboards and screen readers.
#[component]
pub fn CipherWheel(key: RwSignal<u8>) -> impl IntoView {
    let turn = RwSignal::new(-i32::from(key.get_untracked()));
    let held_at = RwSignal::new(None::<i32>);
    Effect::new(move |_| {
        let key = key.get();
        turn.update(|turn| *turn = nearest_turn(*turn, key));
    });

    let ring = |class: &'static str| {
        (0_u8..26)
            .map(|place| {
                view! {
                    <text
                        class=class
                        style=format!("--place: {place}")
                        text-anchor="middle"
                        dominant-baseline="central"
                    >
                        {char::from(b'A' + place).to_string()}
                    </text>
                }
            })
            .collect_view()
    };
    let hold = move |event: PointerEvent| {
        if let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        {
            let _ = target.set_pointer_capture(event.pointer_id());
        }
        held_at.set(pointer_place(&event));
    };
    let drag = move |event: PointerEvent| {
        let (Some(from), Some(to)) = (held_at.get_untracked(), pointer_place(&event)) else {
            return;
        };
        let moved = (to - from + 13).rem_euclid(26) - 13;
        if moved != 0 {
            held_at.set(Some(to));
            key.update(|key| *key = (i32::from(*key) - moved).rem_euclid(26) as u8);
        }
    };

    view! {
        <svg class="cipher-wheel" viewBox="-100 -100 200 200" aria-hidden="true">
            <circle class="wheel-outer" r="99" />
            {ring("wheel-letter wheel-plain")}
            <g
                class="wheel-inner"
                class:wheel-held=move || held_at.get().is_some()
                style=move || format!("transform: rotate(calc(360deg * {} / 26))", turn.get())
                on:pointerdown=hold
                on:pointermove=drag
                on:pointerup=move |_| held_at.set(None)
                on:pointercancel=move |_| held_at.set(None)
            >
                <circle r="72" />
                {ring("wheel-letter wheel-cipher")}
                <path class="wheel-grip" d="M-12 -34h24M-12 -28h24M-12 -22h24" />
            </g>
            <path class="wheel-mark" d="M-9 -99h18v52h-18z" />
            <path class="wheel-core" d="M-8 -8h16v16h-16z" />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wheel_takes_the_short_way_round() {
        assert_eq!(nearest_turn(0, 3), -3);
        assert_eq!(nearest_turn(-25, 0), -26);
        assert_eq!(nearest_turn(0, 25), 1);
    }
}
