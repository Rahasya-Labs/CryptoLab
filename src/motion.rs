//! Whether the site may move by itself. Demos that the reader starts are not affected.

use leptos::prelude::*;

/// Shared through context. Change it with [`Motion::set`], so the choice is remembered.
#[derive(Clone, Copy)]
pub struct Motion(RwSignal<bool>);

impl Motion {
    /// The reader's last choice on this device, or else their system setting.
    pub fn load() -> Self {
        let saved = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item("motion").ok().flatten());
        let motion = Self(RwSignal::new(match saved.as_deref() {
            Some("on") => true,
            Some("off") => false,
            _ => !prefers_less(),
        }));
        motion.mark_page();
        motion
    }

    pub fn is_on(self) -> bool {
        self.0.get()
    }

    pub fn is_on_untracked(self) -> bool {
        self.0.get_untracked()
    }

    pub fn set(self, on: bool) {
        self.0.set(on);
        self.mark_page();
        if let Ok(Some(storage)) = window().local_storage() {
            let _ = storage.set_item("motion", self.name());
        }
    }

    fn name(self) -> &'static str {
        if self.is_on_untracked() { "on" } else { "off" }
    }

    /// Lets the stylesheet stop its own animations too.
    fn mark_page(self) {
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-motion", self.name());
        }
    }
}

fn prefers_less() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches())
}
