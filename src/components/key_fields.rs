//! The numbers an algorithm needs: a slider for any number, a list when only some will do.

use leptos::prelude::*;

use crate::{
    components::panel::{ChoiceField, RangeField},
    library::{Algorithm, Values},
};

/// `key` holds one signal for each of the algorithm's numbers. `named` puts the
/// algorithm's name in each label, for a page that shows several.
#[component]
pub fn KeyFields(
    algorithm: &'static Algorithm,
    key: Vec<RwSignal<u8>>,
    #[prop(optional)] named: bool,
) -> impl IntoView {
    algorithm
        .keys
        .iter()
        .zip(key)
        .map(|(field, value)| {
            let label = if named {
                format!("{} {}", algorithm.name, field.label.to_lowercase())
            } else {
                field.label.to_string()
            };
            match field.values {
                Values::UpTo(max) => {
                    view! { <RangeField id=field.id label max value /> }.into_any()
                }
                Values::Only(choices) => {
                    view! { <ChoiceField id=field.id label choices value /> }.into_any()
                }
            }
        })
        .collect_view()
}
