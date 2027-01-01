//! Splits a lesson into text and demo blocks. `markdown.rs` made the HTML during the build.

use crate::app::BASE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Demo {
    Clock,
    Squares,
    Ladder,
    TwoLetters,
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
    FirstLetters,
    Scytale,
    RailFence,
    Columns,
    HorseVerse,
    Substitution,
    Polybius,
    Workbench,
    Homophones,
    DesHistory,
    DesJourney,
    DesRound,
    DesMixer,
    DesSBox,
    DesKeys,
    DesMachine,
    DesAvalanche,
    DesBlocks,
    DesCrack,
}

#[derive(Debug, PartialEq)]
pub enum Block {
    Html(String),
    Demo(Demo),
}

/// Splits lesson HTML at its demo markers.
///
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
    if !text.is_empty() {
        blocks.push(Block::Html(with_base(text, BASE)));
    }
    text.clear();
}

/// Lesson links start at the root of the site, which may be a folder on its host.
fn with_base(html: &str, base: &str) -> String {
    html.replace("href=\"/", &format!("href=\"{base}/"))
}

/// The id and title of each main heading, for links within the page.
pub fn headings(html: &str) -> Vec<(&str, &str)> {
    html.split("<h2 id=\"")
        .skip(1)
        .filter_map(|rest| rest.split_once("</h2>")?.0.split_once("\">"))
        .collect()
}

fn demo_named(name: &str) -> Result<Demo, String> {
    match name {
        "shift" => Ok(Demo::Shift),
        "clock" => Ok(Demo::Clock),
        "squares" => Ok(Demo::Squares),
        "ladder" => Ok(Demo::Ladder),
        "two-letters" => Ok(Demo::TwoLetters),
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
        "first-letters" => Ok(Demo::FirstLetters),
        "scytale" => Ok(Demo::Scytale),
        "rail-fence" => Ok(Demo::RailFence),
        "columns" => Ok(Demo::Columns),
        "horse-verse" => Ok(Demo::HorseVerse),
        "substitution" => Ok(Demo::Substitution),
        "polybius" => Ok(Demo::Polybius),
        "workbench" => Ok(Demo::Workbench),
        "homophones" => Ok(Demo::Homophones),
        "des-history" => Ok(Demo::DesHistory),
        "des-journey" => Ok(Demo::DesJourney),
        "des-round" => Ok(Demo::DesRound),
        "des-mixer" => Ok(Demo::DesMixer),
        "des-s-box" => Ok(Demo::DesSBox),
        "des-keys" => Ok(Demo::DesKeys),
        "des-machine" => Ok(Demo::DesMachine),
        "des-avalanche" => Ok(Demo::DesAvalanche),
        "des-blocks" => Ok(Demo::DesBlocks),
        "des-crack" => Ok(Demo::DesCrack),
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
            parse_body("<p>Before</p>\n{{demo:shift}}\n<p>After</p>").unwrap(),
            vec![
                Block::Html("<p>Before</p>\n".into()),
                Block::Demo(Demo::Shift),
                Block::Html("<p>After</p>\n".into()),
            ]
        );
    }

    #[test]
    fn headings_can_be_linked_to() {
        assert_eq!(
            headings("<p>A</p>\n<h2 id=\"b-c\">B, c</h2>\n<h2 id=\"d\">D</h2>\n"),
            [("b-c", "B, c"), ("d", "D")]
        );
        for lesson in SECTIONS.iter().flat_map(|s| s.lessons) {
            let headings = headings(lesson.body);
            assert!(headings.len() > 2, "{}", lesson.slug);
            for (id, title) in &headings {
                let same = headings.iter().filter(|other| other.0 == *id);
                assert_eq!(same.count(), 1, "{}: {id}", lesson.slug);
                assert!(!title.contains(['<', '&']), "{}: {title}", lesson.slug);
            }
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
    fn every_hand_cipher_demo_has_a_marker() {
        for (name, demo) in [
            ("first-letters", Demo::FirstLetters),
            ("scytale", Demo::Scytale),
            ("rail-fence", Demo::RailFence),
            ("columns", Demo::Columns),
            ("horse-verse", Demo::HorseVerse),
            ("substitution", Demo::Substitution),
            ("polybius", Demo::Polybius),
            ("workbench", Demo::Workbench),
            ("homophones", Demo::Homophones),
        ] {
            assert_eq!(
                parse_body(&format!("{{{{demo:{name}}}}}")),
                Ok(vec![Block::Demo(demo)])
            );
        }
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
