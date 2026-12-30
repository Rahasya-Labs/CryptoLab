use leptos::prelude::*;

/// Where each letter of a message is written, and in what order the letters are read.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// Row and column of each letter.
    places: Vec<(usize, usize)>,
    /// Letters that are read together, such as one column, in reading order.
    groups: Vec<Vec<usize>>,
    /// Letters in one line of the picture.
    width: usize,
    /// Rows used for writing.
    rows: usize,
}

/// The shortest line that letters are read into.
const LINE: usize = 12;

impl Layout {
    /// `order` is the reading order. Neighbours in it with the same `group` move together.
    pub fn new(
        places: Vec<(usize, usize)>,
        order: &[usize],
        group: impl Fn((usize, usize)) -> usize,
    ) -> Self {
        let groups = order
            .chunk_by(|&a, &b| group(places[a]) == group(places[b]))
            .map(<[usize]>::to_vec)
            .collect();
        let end = |side: fn(&(usize, usize)) -> usize| places.iter().map(side).max();
        Self {
            groups,
            width: end(|place| place.1 + 1)
                .unwrap_or(0)
                .max(LINE.min(places.len()))
                .max(1),
            rows: end(|place| place.0 + 1).unwrap_or(0),
            places,
        }
    }

    /// How many groups there are to read.
    pub fn steps(&self) -> usize {
        self.groups.len()
    }

    /// The letters read after `step` groups, in order.
    fn read(&self, step: usize) -> Vec<usize> {
        self.groups.iter().take(step).flatten().copied().collect()
    }

    /// Column and row of a letter after `step` groups. Rows are counted in halves,
    /// because half a row separates the writing from the reading.
    fn spot(&self, letter: usize, step: usize) -> (usize, usize) {
        match self.read(step).iter().position(|&read| read == letter) {
            Some(place) => (place % self.width, 2 * (self.rows + place / self.width) + 1),
            None => (self.places[letter].1, 2 * self.places[letter].0),
        }
    }

    /// Height of the picture, in half rows.
    fn height(&self) -> usize {
        2 * (self.rows + self.places.len().div_ceil(self.width)) + 1
    }

    /// The place of a letter inside its group, so that a group moves as a wave.
    fn turn(&self, letter: usize) -> usize {
        self.groups
            .iter()
            .find_map(|group| group.iter().position(|&other| other == letter))
            .unwrap_or(0)
    }

    /// The picture in words, for screen readers.
    fn describe(&self, letters: &[char], step: usize) -> String {
        let rows: Vec<String> = (0..self.rows)
            .map(|row| {
                let row = (0..letters.len()).filter(|&letter| self.places[letter].0 == row);
                row.map(|letter| letters[letter]).collect()
            })
            .collect();
        let read: String = self
            .read(step)
            .iter()
            .map(|&letter| letters[letter])
            .collect();
        let read = if read.is_empty() { "nothing" } else { &read };
        format!("Written in rows: {}. Read so far: {read}.", rows.join(", "))
    }
}

/// Letters written in a pattern, which slide into a line below as they are read.
/// Use it with a `StepPlayer`: each step reads one group of the layout.
#[component]
pub fn LetterGrid(
    #[prop(into)] letters: Signal<Vec<char>>,
    #[prop(into)] layout: Signal<Layout>,
    #[prop(into)] step: Signal<usize>,
) -> impl IntoView {
    let tiles = move || {
        let layout = layout.get();
        letters
            .get()
            .into_iter()
            .zip(0..layout.places.len())
            .map(|(letter, index)| {
                let (row, column) = layout.places[index];
                let home = format!("transform: translate({}%, {}%)", 100 * column, 100 * row);
                let layout = layout.clone();
                let turn = layout.turn(index).min(8);
                let place = move || {
                    let (column, half_row) = layout.spot(index, step.get());
                    format!(
                        "transform: translate({}%, {}%); --turn: {turn}",
                        100 * column,
                        50 * half_row
                    )
                };
                view! {
                    <span class="letter-home" style=home></span>
                    <span class="letter-tile" style=place>
                        {letter}
                    </span>
                }
            })
            .collect_view()
    };
    let size = move || {
        let layout = layout.read();
        format!(
            "--columns: {}; --half-rows: {}",
            layout.width,
            layout.height()
        )
    };
    let label = move || layout.read().describe(&letters.read(), step.get());

    view! {
        <div class="letter-grid" style=size role="img" aria-label=label>
            {tiles}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::transposition::scytale_order;

    /// Six letters in two rows, read down the columns.
    fn layout() -> Layout {
        let places = (0..6).map(|place| (place / 3, place % 3)).collect();
        Layout::new(places, &scytale_order(6, 2), |place| place.1)
    }

    #[test]
    fn a_step_reads_one_column() {
        let layout = layout();
        assert_eq!(layout.steps(), 3);
        assert_eq!(layout.read(1), [0, 3]);
        assert_eq!(layout.read(9), [0, 3, 1, 4, 2, 5]);
    }

    #[test]
    fn letters_move_from_the_rows_to_the_line() {
        let layout = layout();
        assert_eq!(layout.spot(3, 0), (0, 2));
        assert_eq!(layout.spot(3, 1), (1, 5));
        assert_eq!(layout.spot(4, 1), (1, 2));
        assert_eq!(layout.height(), 7);
    }

    #[test]
    fn the_picture_is_described() {
        let letters: Vec<char> = "MEETME".chars().collect();
        assert_eq!(
            layout().describe(&letters, 1),
            "Written in rows: MEE, TME. Read so far: MT."
        );
    }

    #[test]
    fn nothing_to_show_is_fine() {
        let empty = Layout::new(Vec::new(), &[], |place| place.0);
        assert_eq!((empty.steps(), empty.width, empty.height()), (0, 1, 1));
    }
}
