//! The moving background: a kolam that draws itself around a grid of dots.
//!
//! A real SHA-256 value decides which dots are joined. Every so often the value is
//! hashed again, and the old kolam gives way to the next from one point outwards.
//! A press starts this from the place pressed, and lines near the mouse light up.

use std::time::Duration;

use leptos::{html::Canvas, prelude::*, wasm_bindgen::JsCast};
use web_sys::CanvasRenderingContext2d;

use crate::{algorithms::sha256::digest, motion::Motion, theme::Theme};

/// Distance between dots, in CSS pixels.
const STEP: f64 = 60.0;
/// Milliseconds: between kolams, for the change to travel one pixel, for one dot's lines to change.
const WAIT: u64 = 12_000;
const TRAVEL: f64 = 1.8;
const CHANGE: f64 = 1500.0;
/// How far the mouse reaches, in CSS pixels.
const REACH: f64 = 190.0;
/// Text sits here, so the kolam stays faint behind it.
const QUIET: &str =
    ".site-header .container, .outline, .lesson, .page, .roadmap, .site-footer .container";
/// These hide the kolam, so nothing is drawn behind them.
const SOLID: &str = ".site-header, .hero, .demo, .algorithm-nav";
/// Milliseconds between frames. Drawing slowly needs no more, and phones stay cool.
const FRAME: f64 = 30.0;
/// Right, down, left, up.
const SIDES: [(f64, f64); 4] = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];

/// For one dot: whether the line crosses over to the next dot on each of [`SIDES`].
type Joins = [bool; 4];

#[derive(Clone, Default)]
struct Field {
    columns: usize,
    rows: usize,
    seed: [u8; 32],
    before: Vec<Joins>,
    after: Vec<Joins>,
    /// Where the change starts, and when.
    origin: (f64, f64),
    started: f64,
    mouse: Option<(f64, f64)>,
    /// When the last frame was drawn.
    drawn: f64,
    /// A frame has been asked for.
    drawing: bool,
}

/// The joins of every dot, row by row. The kolam is the same on all eight sides of its
/// centre, and lines never leave the grid.
fn kolam(hash: &[u8; 32], columns: usize, rows: usize) -> Vec<Joins> {
    let (columns, rows) = (columns as i32, rows as i32);
    let joined = |x: i32, y: i32, (dx, dy): (i32, i32)| {
        let (to_x, to_y) = (x + dx, y + dy);
        if to_x < 0 || to_y < 0 || to_x >= columns || to_y >= rows {
            return false;
        }
        // Twice the distance from the centre to the middle of this join.
        let across = (x + to_x - (columns - 1)).unsigned_abs();
        let down = (y + to_y - (rows - 1)).unsigned_abs();
        let (far, near) = (across.max(down), across.min(down));
        let bit = (far * 7 + near * 13) as usize % 256;
        hash[bit / 8] & (0x80 >> (bit % 8)) != 0
    };
    (0..rows)
        .flat_map(|y| (0..columns).map(move |x| (x, y)))
        .map(|(x, y)| [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|side| joined(x, y, side)))
        .collect()
}

/// How far a dot's lines have changed, from 0 to 1, when the change began `elapsed` ms ago.
fn progress(elapsed: f64, distance: f64) -> f64 {
    ((elapsed - distance * TRAVEL) / CHANGE).clamp(0.0, 1.0)
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn window_size() -> (f64, f64) {
    let size = |value: Result<leptos::wasm_bindgen::JsValue, _>| {
        value.ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
    };
    (size(window().inner_width()), size(window().inner_height()))
}

fn now() -> f64 {
    window().performance().map_or(0.0, |clock| clock.now())
}

impl Field {
    /// Fits the field to the window without moving anything.
    fn fit(&mut self, (width, height): (f64, f64)) {
        self.columns = (width / STEP).ceil() as usize;
        self.rows = (height / STEP).ceil() as usize;
        self.after = kolam(&self.seed, self.columns, self.rows);
        self.before = self.after.clone();
    }

    /// Hashes the seed and draws the next kolam outwards from `origin`.
    fn next(&mut self, origin: (f64, f64)) {
        self.seed = digest(&self.seed);
        let new = kolam(&self.seed, self.columns, self.rows);
        self.before = std::mem::replace(&mut self.after, new);
        self.origin = origin;
        self.started = now();
    }

    fn is_moving(&self) -> bool {
        let across = STEP * (self.columns + self.rows) as f64;
        now() - self.started < across * TRAVEL + CHANGE
    }
}

/// Adds the line around the dot at `(x, y)` to the path, as far as `part` of its length.
/// Joined sides cross at 45 degrees halfway to the next dot; the others curve round.
fn trace(context: &CanvasRenderingContext2d, (x, y): (f64, f64), joins: Joins, part: f64) {
    const POINTS: usize = 7;
    let end = |side: usize, other: usize| {
        let ((ax, ay), (bx, by)) = (SIDES[side], SIDES[other]);
        let (reach, turn) = if joins[side] { (0.5, 1.0) } else { (0.3, 0.0) };
        let start = (ax * reach, ay * reach);
        let pull = 0.17;
        (
            start,
            (
                start.0 + (bx - ax * turn) * pull,
                start.1 + (by - ay * turn) * pull,
            ),
        )
    };
    for side in 0..4 {
        let next = (side + 1) % 4;
        let ((a, b), (d, c)) = (end(side, next), end(next, side));
        for point in 0..=POINTS {
            let t = part * point as f64 / POINTS as f64;
            let s = 1.0 - t;
            let along = |a: f64, b: f64, c: f64, d: f64| {
                s * s * s * a + 3.0 * s * s * t * b + 3.0 * s * t * t * c + t * t * t * d
            };
            let (px, py) = (along(a.0, b.0, c.0, d.0), along(a.1, b.1, c.1, d.1));
            if point == 0 {
                context.move_to(x + px * STEP, y + py * STEP);
            } else {
                context.line_to(x + px * STEP, y + py * STEP);
            }
        }
    }
}

/// Where the elements that match `selector` are on the screen now.
fn areas(selector: &str) -> Vec<web_sys::DomRect> {
    let Ok(found) = document().query_selector_all(selector) else {
        return Vec::new();
    };
    (0..found.length())
        .filter_map(|index| found.item(index)?.dyn_into::<web_sys::Element>().ok())
        .map(|element| element.get_bounding_client_rect())
        .collect()
}

/// Whether an area holds the point, with `margin` added on every side.
fn holds(area: &web_sys::DomRect, (x, y): (f64, f64), margin: f64) -> bool {
    x > area.left() - margin
        && x < area.right() + margin
        && y > area.top() - margin
        && y < area.bottom() + margin
}

/// Draws one frame. Returns `None` if the browser has no canvas to draw on.
fn draw(canvas: &web_sys::HtmlCanvasElement, field: &Field) -> Option<()> {
    let context: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    let style = window().get_computed_style(canvas).ok()??;
    let colour = style.get_property_value("--haldi").ok()?;
    let (quiet, solid) = (areas(QUIET), areas(SOLID));

    let (width, height) = window_size();
    context.clear_rect(0.0, 0.0, width, height);
    context.set_stroke_style_str(&colour);
    context.set_fill_style_str(&colour);
    context.set_line_width(2.0);
    let left = (width - field.columns as f64 * STEP + STEP) / 2.0;
    let top = (height - field.rows as f64 * STEP + STEP) / 2.0;
    let elapsed = now() - field.started;
    for (index, (&before, &after)) in field.before.iter().zip(&field.after).enumerate() {
        let x = left + (index % field.columns) as f64 * STEP;
        let y = top + (index / field.columns) as f64 * STEP;
        // Lines reach half a step from their dot.
        if solid.iter().any(|area| holds(area, (x, y), -STEP / 2.0)) {
            continue;
        }
        let done = progress(elapsed, distance((x, y), field.origin));
        let near = field.mouse.map_or(0.0, |mouse| {
            (1.0 - distance((x, y), mouse) / REACH).max(0.0)
        });
        let is_quiet = quiet.iter().any(|area| holds(area, (x, y), STEP / 2.0));
        let strength = (0.3 + 0.5 * near) * if is_quiet { 0.3 } else { 1.0 };
        let line = |joins, alpha: f64, part| {
            if alpha > 0.004 {
                context.set_global_alpha(alpha);
                context.begin_path();
                trace(&context, (x, y), joins, part);
                context.stroke();
            }
        };
        if before == after {
            line(after, strength, 1.0);
        } else {
            // The old line is rubbed out first, then the new one is drawn.
            line(before, strength * (1.0 - done / 0.35).max(0.0), 1.0);
            let part = ((done - 0.35) / 0.65).max(0.0);
            if part > 0.0 {
                line(after, strength, part);
            }
        }
        context.set_global_alpha(strength);
        context.fill_rect(x - 2.5, y - 2.5, 5.0, 5.0);
    }
    Some(())
}

/// Sits behind every page. It is decoration, so screen readers skip it.
#[component]
pub fn KolamField() -> impl IntoView {
    let canvas = NodeRef::<Canvas>::new();
    let motion = expect_context::<Motion>();
    let theme = expect_context::<RwSignal<Theme>>();
    let field = StoredValue::new(Field {
        seed: digest(b"CryptoLab"),
        ..Field::default()
    });

    // Keeps drawing only while something moves, so an idle page costs nothing.
    fn frame(canvas: NodeRef<Canvas>, field: StoredValue<Field>) {
        if field.with_value(|field| field.drawing) {
            return;
        }
        field.update_value(|field| field.drawing = true);
        request_animation_frame(move || {
            field.update_value(|field| field.drawing = false);
            if now() - field.with_value(|field| field.drawn) < FRAME {
                frame(canvas, field);
                return;
            }
            field.update_value(|field| field.drawn = now());
            if let Some(canvas) = canvas.get_untracked() {
                field.with_value(|field| draw(&canvas, field));
            }
            if field.with_value(Field::is_moving) {
                frame(canvas, field);
            }
        });
    }
    let redraw_from = move |origin| {
        if motion.is_on_untracked() && !field.with_value(Field::is_moving) {
            field.update_value(|field| field.next(origin));
            frame(canvas, field);
        }
    };
    let fit = move || {
        let Some(canvas) = canvas.get_untracked() else {
            return;
        };
        let (width, height) = window_size();
        let sharpness = window().device_pixel_ratio().min(2.0);
        canvas.set_width((width * sharpness) as u32);
        canvas.set_height((height * sharpness) as u32);
        if let Ok(Some(context)) = canvas.get_context("2d") {
            let _ = context
                .unchecked_into::<CanvasRenderingContext2d>()
                .scale(sharpness, sharpness);
        }
        field.update_value(|field| field.fit((width, height)));
    };

    Effect::new(move |_| {
        if canvas.get().is_some() {
            fit();
            redraw_from((0.0, 0.0));
            frame(canvas, field);
        }
    });
    // Redraw in the new colours, or without the light of the mouse.
    Effect::new(move |_| {
        theme.track();
        if !motion.is_on() {
            field.update_value(|field| {
                field.mouse = None;
                field.started = f64::MIN;
            });
        }
        frame(canvas, field);
    });

    let timer = set_interval_with_handle(
        move || {
            if !document().hidden() {
                // A different corner each time.
                let (width, height) = window_size();
                let corner = field.with_value(|field| field.seed[0]);
                redraw_from((
                    width * f64::from(corner & 1),
                    height * f64::from(corner >> 1 & 1),
                ));
            }
        },
        Duration::from_millis(WAIT),
    );
    let listeners = [
        window_event_listener(leptos::ev::resize, move |_| {
            fit();
            frame(canvas, field);
        }),
        window_event_listener(leptos::ev::scroll, move |_| frame(canvas, field)),
        window_event_listener(leptos::ev::pointerdown, move |event| {
            redraw_from((event.client_x().into(), event.client_y().into()));
        }),
        window_event_listener(leptos::ev::pointermove, move |event| {
            if motion.is_on_untracked() && event.pointer_type() == "mouse" {
                let mouse = (event.client_x().into(), event.client_y().into());
                field.update_value(|field| field.mouse = Some(mouse));
                frame(canvas, field);
            }
        }),
    ];
    on_cleanup(move || {
        if let Ok(timer) = timer {
            timer.clear();
        }
        for listener in listeners {
            listener.remove();
        }
    });

    view! { <canvas class="kolam-field" node_ref=canvas aria-hidden="true"></canvas> }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbouring_dots_agree_on_their_join() {
        let (columns, rows) = (9, 6);
        let joins = kolam(&digest(b"kolam"), columns, rows);
        for y in 0..rows {
            for x in 0..columns {
                let here = joins[y * columns + x];
                if x + 1 < columns {
                    assert_eq!(here[0], joins[y * columns + x + 1][2]);
                } else {
                    assert!(!here[0]);
                }
                if y + 1 < rows {
                    assert_eq!(here[1], joins[(y + 1) * columns + x][3]);
                } else {
                    assert!(!here[1]);
                }
            }
        }
    }

    #[test]
    fn the_kolam_mirrors_left_to_right() {
        let joins = kolam(&digest(b"kolam"), 7, 7);
        for y in 0..7 {
            for x in 0..7 {
                let (here, there) = (joins[y * 7 + x], joins[y * 7 + 6 - x]);
                assert_eq!([here[0], here[1]], [there[2], there[1]]);
            }
        }
    }

    #[test]
    fn another_hash_gives_another_kolam() {
        assert_ne!(kolam(&digest(b"a"), 9, 9), kolam(&digest(b"b"), 9, 9));
    }

    #[test]
    fn the_change_reaches_near_dots_first() {
        assert_eq!(progress(0.0, 0.0), 0.0);
        assert!(progress(800.0, 10.0) > progress(800.0, 100.0));
        assert_eq!(progress(1e6, 2000.0), 1.0);
    }
}
