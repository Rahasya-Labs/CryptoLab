use leptos::prelude::*;

use crate::components::icon::{Icon, IconView};

/// How far a cipher, or a story about one, can be trusted.
#[derive(Clone, Copy)]
pub enum Status {
    Historical,
    Broken,
    Legacy,
    Current,
    Debated,
}

impl Status {
    /// Every status, its label and when to use it.
    pub const ALL: [(Self, &str); 5] = [
        (
            Self::Historical,
            "Used in the past. Interesting, not for real secrets.",
        ),
        (Self::Broken, "A practical attack is known. Never use it."),
        (
            Self::Legacy,
            "Still found in old systems. Do not choose it for new ones.",
        ),
        (
            Self::Current,
            "Recommended today by a named standard. Link that standard.",
        ),
        (
            Self::Debated,
            "Historians disagree. Say what the disagreement is.",
        ),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Historical => "Historical",
            Self::Broken => "Broken",
            Self::Legacy => "Legacy",
            Self::Current => "Current",
            Self::Debated => "Debated",
        }
    }

    fn class(self) -> &'static str {
        match self {
            Self::Broken => "badge badge-broken",
            Self::Debated => "badge badge-warning",
            Self::Current => "badge badge-current",
            Self::Historical | Self::Legacy => "badge",
        }
    }
}

/// The word carries the meaning. Red is the colour of the whole site, so a broken
/// cipher also gets a filled badge and a warning sign.
#[component]
pub fn Badge(status: Status) -> impl IntoView {
    let sign = matches!(status, Status::Broken).then(|| view! { <IconView icon=Icon::Warning /> });
    view! {
        <span class=status.class()>
            {sign} {status.label()}
        </span>
    }
}
