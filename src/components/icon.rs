//! Icons. Interface icons are line drawings; data glyphs are built from the
//! same square cells as the logo.

use leptos::prelude::*;

#[derive(Clone, Copy)]
pub enum Icon {
    ArrowLeft,
    ArrowRight,
    Check,
    Cross,
    Moon,
    Pause,
    Play,
    Restart,
    Sun,
    Warning,
}

impl Icon {
    fn path(self) -> &'static str {
        match self {
            Self::ArrowLeft => "M20 12H5M11 5l-7 7 7 7",
            Self::ArrowRight => "M4 12h15M13 5l7 7-7 7",
            Self::Check => "M4.5 12.5l5 5 10-11",
            Self::Cross => "M6 6l12 12M18 6L6 18",
            Self::Moon => "M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z",
            Self::Pause => "M8 5v14M16 5v14",
            Self::Play => "M7 4.5v15l12-7.5z",
            Self::Restart => "M4 4v5.5h5.5M4.6 9.5A8 8 0 1 1 4 13",
            Self::Sun => {
                "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"
            }
            Self::Warning => "M12 3.5 2.5 20h19zM12 10v4.5M12 17v.5",
        }
    }
}

impl Icon {
    pub const ALL: [(Self, &str); 10] = [
        (Self::ArrowLeft, "ArrowLeft"),
        (Self::ArrowRight, "ArrowRight"),
        (Self::Check, "Check"),
        (Self::Cross, "Cross"),
        (Self::Moon, "Moon"),
        (Self::Pause, "Pause"),
        (Self::Play, "Play"),
        (Self::Restart, "Restart"),
        (Self::Sun, "Sun"),
        (Self::Warning, "Warning"),
    ];
}

/// A decorative icon. The text beside it, or the button's label, carries the meaning.
#[component]
pub fn IconView(icon: Icon) -> impl IntoView {
    view! {
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true">
            <path d=icon.path() />
        </svg>
    }
}

/// Five rows of five cells; `#` is filled.
pub type Glyph = [&'static str; 5];

pub const SPEECH: Glyph = ["#####", "#.#.#", "#####", ".#...", "....."];
pub const PADLOCK: Glyph = [".###.", ".#.#.", "#####", "##.##", "#####"];

#[component]
pub fn GlyphView(glyph: Glyph) -> impl IntoView {
    let mut cells = String::new();
    for (y, row) in glyph.iter().enumerate() {
        for (x, _) in row.bytes().enumerate().filter(|(_, cell)| *cell == b'#') {
            cells.push_str(&format!("M{x}.05 {y}.05h.9v.9h-.9z"));
        }
    }
    view! {
        <svg class="glyph" viewBox="0 0 5 5" aria-hidden="true">
            <path d=cells />
        </svg>
    }
}
