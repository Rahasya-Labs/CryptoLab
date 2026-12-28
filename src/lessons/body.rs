//! Turns a lesson's Markdown into text and demo blocks.

use pulldown_cmark::{Options, Parser, html};

use crate::app::BASE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Demo {
    Shift,
    Encoding,
    TimelineEarly,
    TimelineModern,
    TryEveryKey,
    ShiftSteps,
    ShiftRows,
    Xor,
    CompareHashes,
    CipherWheel,
    SendMessage,
    Hanuman,
}

#[derive(Debug, PartialEq)]
pub enum Block {
    Html(String),
    Demo(Demo),
}

/// Splits lesson Markdown at its demo markers and renders the text between them.
///
/// Raw HTML passes through, so only use this on lesson files, never on reader input.
/// The error names the unknown demo.
pub fn parse_body(source: &str) -> Result<Vec<Block>, String> {
    let mut blocks = Vec::new();
    let mut text = String::new();
    for line in source.lines() {
        let marker = line
            .trim()
            .strip_prefix("{{demo:")
            .and_then(|rest| rest.strip_suffix("}}"));
        if let Some(name) = marker {
            push_html(&mut blocks, &mut text);
            blocks.push(Block::Demo(demo_named(name)?));
        } else {
            text.push_str(line);
            text.push('\n');
        }
    }
    push_html(&mut blocks, &mut text);
    Ok(blocks)
}

fn push_html(blocks: &mut Vec<Block>, text: &mut String) {
    if !text.trim().is_empty() {
        let mut rendered = String::new();
        html::push_html(&mut rendered, Parser::new_ext(text, Options::ENABLE_TABLES));
        for (id, _) in headings(text) {
            rendered = rendered.replacen("<h2>", &format!("<h2 id=\"{id}\">"), 1);
        }
        blocks.push(Block::Html(with_base(&rendered, BASE)));
    }
    text.clear();
}

/// Lesson links start at the root of the site, which may be a folder on its host.
fn with_base(html: &str, base: &str) -> String {
    html.replace("href=\"/", &format!("href=\"{base}/"))
}

/// The id and title of each main heading, for links within the page.
pub fn headings(source: &str) -> Vec<(String, &str)> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(|title| {
            let words = title.split(|c: char| !c.is_ascii_alphanumeric());
            let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
            (words.join("-").to_ascii_lowercase(), title)
        })
        .collect()
}

fn demo_named(name: &str) -> Result<Demo, String> {
    match name {
        "shift" => Ok(Demo::Shift),
        "encoding" => Ok(Demo::Encoding),
        "timeline-early" => Ok(Demo::TimelineEarly),
        "timeline-modern" => Ok(Demo::TimelineModern),
        "try-every-key" => Ok(Demo::TryEveryKey),
        "shift-steps" => Ok(Demo::ShiftSteps),
        "shift-rows" => Ok(Demo::ShiftRows),
        "xor" => Ok(Demo::Xor),
        "compare-hashes" => Ok(Demo::CompareHashes),
        "cipher-wheel" => Ok(Demo::CipherWheel),
        "hanuman" => Ok(Demo::Hanuman),
        "send-message" => Ok(Demo::SendMessage),
        _ => Err(format!("unknown demo: {name}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lessons::SECTIONS;

    #[test]
    fn demo_marker_splits_text() {
        assert_eq!(
            parse_body("Before\n\n{{demo:shift}}\n\nAfter").unwrap(),
            vec![
                Block::Html("<p>Before</p>\n".into()),
                Block::Demo(Demo::Shift),
                Block::Html("<p>After</p>\n".into()),
            ]
        );
    }

    #[test]
    fn headings_can_be_linked_to() {
        let source = "## Rama’s ring, again\n\nText\n\n{{demo:shift}}\n\n## Sources";
        assert_eq!(
            headings(source),
            [
                ("rama-s-ring-again".into(), "Rama’s ring, again"),
                ("sources".into(), "Sources")
            ]
        );
        for lesson in SECTIONS.iter().flat_map(|s| s.lessons) {
            let blocks = format!("{:?}", parse_body(lesson.body).unwrap());
            let headings = headings(lesson.body);
            for (id, title) in &headings {
                assert_eq!(
                    blocks.matches(&format!("<h2 id=\\\"{id}\\\">")).count(),
                    1,
                    "{}: {title}",
                    lesson.slug
                );
            }
            assert_eq!(blocks.matches("<h2").count(), headings.len());
        }
    }

    #[test]
    fn the_puppet_has_a_marker() {
        assert_eq!(
            parse_body("{{demo:hanuman}}").unwrap(),
            [Block::Demo(Demo::Hanuman)]
        );
    }

    #[test]
    fn links_within_the_site_get_its_base() {
        let html =
            "<a href=\"/learn/a\">A</a> <a href=\"https://b.in/\">B</a> <a href=\"#c\">C</a>";
        assert_eq!(with_base(html, ""), html);
        assert_eq!(
            with_base(html, "/CryptoLab"),
            html.replace("/learn/a", "/CryptoLab/learn/a")
        );
    }

    #[test]
    fn unknown_demo_is_an_error() {
        assert!(parse_body("{{demo:nope}}").unwrap_err().contains("nope"));
    }

    #[test]
    fn every_lesson_parses() {
        for lesson in SECTIONS.iter().flat_map(|s| s.lessons) {
            assert!(parse_body(lesson.body).is_ok(), "{}", lesson.slug);
        }
    }
}
