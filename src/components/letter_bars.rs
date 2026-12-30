use leptos::prelude::*;

/// Puts the most common first. Equal counts keep their order.
pub fn by_count(bars: Vec<(String, u32)>) -> Vec<(String, u32)> {
    let most = bars.iter().map(|bar| bar.1).max().unwrap_or(0);
    // Going through the counts needs no sorting code, which would add to the download.
    (0..=most)
        .rev()
        .flat_map(|count| bars.iter().filter(move |bar| bar.1 == count).cloned())
        .collect()
}

/// The letters A to Z and their counts, the most common first.
pub fn ranked(counts: &[u32; 26]) -> Vec<(String, u32)> {
    let names = (b'A'..=b'Z').map(|letter| char::from(letter).to_string());
    by_count(names.zip(counts.iter().copied()).collect())
}

/// How often each letter or sign appears. `top` is the count that fills the full height,
/// so that two charts can share a scale. The numbers are also there as text.
#[component]
pub fn LetterBars(
    title: &'static str,
    #[prop(into)] bars: Signal<Vec<(String, u32)>>,
    #[prop(into)] top: Signal<u32>,
) -> impl IntoView {
    let columns = move || {
        // Names need room, so only short charts show them under the bars.
        let named = bars.read().len() <= 26;
        bars.get()
            .into_iter()
            .map(|(name, count)| {
                let height = format!("--height: {count}; --top: {}", top.get().max(1));
                view! {
                    <div class="letter-bar">
                        <span style=height></span>
                        {named.then_some(name)}
                    </div>
                }
            })
            .collect_view()
    };
    let numbers = move || {
        let bars = bars.get().into_iter().filter(|bar| bar.1 > 0);
        let bars: Vec<String> = bars
            .map(|(name, count)| format!("{name} {count}"))
            .collect();
        if bars.is_empty() {
            "Nothing to count yet.".to_string()
        } else {
            bars.join(", ")
        }
    };
    view! {
        <figure class="letter-bars">
            <figcaption>{title}</figcaption>
            <div class="letter-bars-chart" aria-hidden="true">
                {columns}
            </div>
            <details>
                <summary>"Show the numbers"</summary>
                <p>{numbers}</p>
            </details>
        </figure>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_most_common_letter_comes_first() {
        let mut counts = [0; 26];
        (counts[4], counts[19], counts[0]) = (3, 5, 3);
        let names: Vec<String> = ranked(&counts).into_iter().map(|bar| bar.0).collect();
        assert_eq!(names[..4], ["T", "A", "E", "B"]);
        assert_eq!(names.len(), 26);
    }
}
