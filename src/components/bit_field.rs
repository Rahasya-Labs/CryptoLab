//! Bits drawn as squares that travel. Each square keeps its identity, so the reader can
//! follow one bit through a shuffle.

use leptos::prelude::*;

/// Where one square is and what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bit {
    pub column: f32,
    pub row: f32,
    pub on: bool,
    /// Drawn with a dashed edge, to point it out.
    pub marked: bool,
    /// Faded away. A square can travel somewhere and vanish there.
    pub gone: bool,
}

impl Bit {
    pub fn new(column: f32, row: f32, on: bool) -> Self {
        Self {
            column,
            row,
            on,
            marked: false,
            gone: false,
        }
    }

    /// The square at `place` of a block that is `columns` wide.
    pub fn at(place: usize, columns: usize, on: bool) -> Self {
        Self::new((place % columns) as f32, (place / columns) as f32, on)
    }

    pub fn moved(mut self, columns: f32, rows: f32) -> Self {
        self.column += columns;
        self.row += rows;
        self
    }

    pub fn gone(mut self, gone: bool) -> Self {
        self.gone = gone;
        self
    }

    pub fn marked(mut self, marked: bool) -> Self {
        self.marked = marked;
        self
    }
}

/// Words beside the squares: column, row, text.
pub type Label = (f32, f32, String);

/// One moment of the picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// Always the same number of squares, in the same order.
    pub bits: Vec<Bit>,
    pub labels: Vec<Label>,
    /// The digits change only when the squares have arrived.
    pub late: bool,
}

#[component]
pub fn BitField(
    /// The size of the picture, in squares.
    columns: f32,
    rows: f32,
    #[prop(into)] frame: Signal<Frame>,
    /// What the picture shows, in words.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView {
    let count = frame.read_untracked().bits.len();
    let bits = (0..count)
        .map(|index| {
            let bit = Memo::new(move |_| frame.read().bits[index]);
            let place = move || {
                let Bit { column, row, .. } = bit.get();
                format!(
                    "transform: translate({}%, {}%); --turn: {}",
                    100.0 * column,
                    100.0 * row,
                    index / 8 % 8
                )
            };
            view! {
                <span
                    class="field-bit"
                    class:field-on=move || bit.get().on
                    class:field-marked=move || bit.get().marked
                    class:field-gone=move || bit.get().gone
                    style=place
                >
                    <i>"0"</i>
                    <b>"1"</b>
                </span>
            }
        })
        .collect_view();
    let labels = move || {
        frame
            .get()
            .labels
            .into_iter()
            .map(|(column, row, text)| {
                let place = format!(
                    "left: {}%; top: {}%",
                    100.0 * column / columns,
                    100.0 * row / rows
                );
                view! { <span class="field-label" style=place>{text}</span> }
            })
            .collect_view()
    };
    view! {
        <div
            class="bit-field"
            class:field-late=move || frame.read().late
            style=format!("--columns: {columns}; --rows: {rows}")
            role="img"
            aria-label=label
        >
            {labels}
            {bits}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_fill_rows_and_move() {
        let bit = Bit::at(9, 8, true);
        assert_eq!((bit.column, bit.row), (1.0, 1.0));
        let bit = bit.moved(0.5, 2.0).gone(true);
        assert_eq!((bit.column, bit.row, bit.gone), (1.5, 3.0, true));
    }
}
