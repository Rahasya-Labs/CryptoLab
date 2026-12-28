use leptos::prelude::*;

/// Line drawings for the course sections. They mark a section and say nothing
/// about how its ciphers work.
#[derive(Clone, Copy)]
pub enum Symbol {
    Diya,
    Chakra,
    Temple,
    Shankh,
    Lotus,
}

impl Symbol {
    pub const ALL: [(Self, &str); 5] = [
        (Self::Diya, "Diya"),
        (Self::Chakra, "Chakra"),
        (Self::Temple, "Temple"),
        (Self::Shankh, "Shankh"),
        (Self::Lotus, "Lotus"),
    ];

    fn path(self) -> &'static str {
        match self {
            Self::Diya => {
                "M8 38h48c-2 12-12 18-24 18S10 50 8 38zM32 10c8 9 8 17 0 24-8-7-8-15 0-24zM16 46q16 6 32 0"
            }
            Self::Chakra => {
                "M32 10a22 22 0 1 0 0 44 22 22 0 0 0 0-44zM32 25a7 7 0 1 0 0 14 7 7 0 0 0 0-14z"
            }
            Self::Temple => {
                "M12 58V44h40v14zM16 44c0-16 3-24 11-28h10c8 4 11 12 11 28M32 44V16M25 16q-3-3 0-6h14q3 3 0 6zM29 10q-3-4 3-7 6 3 3 7M27 58v-7q5-5 10 0v7"
            }
            Self::Shankh => {
                "M32 4c3 4 5 7 5 11 9 3 15 10 15 19 0 12-9 18-15 26-2-3-3-5-4-8-9-2-17-8-19-18-1-9 4-16 13-19 1-4 3-7 6-11zM26 15q6 4 11 0M15 27q8 5 17 4M14 36q6 6 15 6M40 23c8 6 7 19-6 29-4-11-1-21 6-29z"
            }
            Self::Lotus => {
                "M32 12c9 9 11 22 0 36-11-14-9-27 0-36zM32 48c-13 0-20-8-21-21 6 0 11 3 14 7M32 48c13 0 20-8 21-21-6 0-11 3-14 7M32 48C20 54 10 50 5 41c4-2 6-2 9-2M32 48c12 6 22 2 27-7-4-2-6-2-9-2"
            }
        }
    }
}

#[component]
pub fn SymbolView(symbol: Symbol) -> impl IntoView {
    let spokes = matches!(symbol, Symbol::Chakra).then(|| {
        (0..16)
            .map(|spoke| {
                view! {
                    <path style=format!("--spoke: {spoke}") class="spoke" d="M32 25V10l4-6 2 7" />
                }
            })
            .collect_view()
    });
    view! {
        <svg class="symbol" viewBox="0 0 64 64" aria-hidden="true">
            <path d=symbol.path() />
            {spokes}
        </svg>
    }
}
