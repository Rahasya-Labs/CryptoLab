//! Renders lesson Markdown. The build script runs this, so it is not part of the site.

use pulldown_cmark::{Options, Parser, html};

/// Lesson HTML, with ids on the main headings. Demo markers stay, each on its own line.
///
/// Raw HTML passes through, so only use this on lesson files, never on reader input.
pub fn render(source: &str) -> String {
    let mut rendered = String::new();
    let mut text = String::new();
    for line in source.lines() {
        if line.trim().starts_with("{{demo:") {
            push(&mut rendered, &mut text);
            rendered.push_str(line.trim());
            rendered.push('\n');
        } else {
            text.push_str(line);
            text.push('\n');
        }
    }
    push(&mut rendered, &mut text);
    rendered
}

fn push(rendered: &mut String, text: &mut String) {
    let mut part = String::new();
    html::push_html(&mut part, Parser::new_ext(text, Options::ENABLE_TABLES));
    for title in text.lines().filter_map(|line| line.strip_prefix("## ")) {
        part = part.replacen("<h2>", &format!("<h2 id=\"{}\">", id(title)), 1);
    }
    rendered.push_str(&part);
    text.clear();
}

fn id(title: &str) -> String {
    let words = title.split(|c: char| !c.is_ascii_alphanumeric());
    let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
    words.join("-").to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_stay_between_the_text() {
        assert_eq!(
            render("Before\n\n{{demo:shift}}\n\n*After*"),
            "<p>Before</p>\n{{demo:shift}}\n<p><em>After</em></p>\n"
        );
    }

    #[test]
    fn headings_get_ids() {
        assert_eq!(
            render("## Rama’s ring, again\n\n{{demo:shift}}\n\n## Sources"),
            "<h2 id=\"rama-s-ring-again\">Rama’s ring, again</h2>\n{{demo:shift}}\n<h2 id=\"sources\">Sources</h2>\n"
        );
    }
}
