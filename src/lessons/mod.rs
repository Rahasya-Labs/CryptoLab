//! The catalogue of lessons, in teaching order.

pub mod body;
pub mod history;

pub struct Lesson {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    /// Markdown, with demo markers.
    pub body: &'static str,
}

pub struct Section {
    pub slug: &'static str,
    pub title: &'static str,
    pub lessons: &'static [Lesson],
}

pub static SECTIONS: &[Section] = &[Section {
    slug: "introduction",
    title: "Introduction to cryptography",
    lessons: &[
        Lesson {
            slug: "what-is-cryptography",
            title: "What is cryptography?",
            summary: "One private message, a key, and someone listening in.",
            body: include_str!("../../content/introduction/what-is-cryptography.md"),
        },
        Lesson {
            slug: "what-it-protects",
            title: "What does it protect?",
            summary: "Four promises cryptography can make, and what it cannot do.",
            body: include_str!("../../content/introduction/what-it-protects.md"),
        },
        Lesson {
            slug: "encoding-encryption-hashing",
            title: "Encoding, encryption, hashing and hiding",
            summary: "Four things that look alike and do very different jobs.",
            body: include_str!("../../content/introduction/encoding-encryption-hashing.md"),
        },
        Lesson {
            slug: "history-before-computers",
            title: "Secret writing before computers",
            summary: "From ancient Egypt and India to the telegraph.",
            body: include_str!("../../content/introduction/history-before-computers.md"),
        },
        Lesson {
            slug: "secret-writing-in-india",
            title: "Secret writing in India",
            summary: "From a warning in the Mahabharata to a proof from Kanpur.",
            body: include_str!("../../content/introduction/secret-writing-in-india.md"),
        },
        Lesson {
            slug: "history-modern",
            title: "From machines to the internet",
            summary: "How codebreaking became engineering, then public science.",
            body: include_str!("../../content/introduction/history-modern.md"),
        },
        Lesson {
            slug: "what-makes-a-cipher-strong",
            title: "What makes a cipher strong?",
            summary: "Why the key should be the only secret.",
            body: include_str!("../../content/introduction/what-makes-a-cipher-strong.md"),
        },
        Lesson {
            slug: "map-of-modern-cryptography",
            title: "A map of modern cryptography",
            summary: "The main tools, and how they work together.",
            body: include_str!("../../content/introduction/map-of-modern-cryptography.md"),
        },
    ],
}];

/// Finds a lesson by address. The index points into the section's lessons.
pub fn find(section: &str, lesson: &str) -> Option<(&'static Section, usize)> {
    let section = SECTIONS.iter().find(|s| s.slug == section)?;
    let index = section.lessons.iter().position(|l| l.slug == lesson)?;
    Some((section, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn introduction_lessons_are_in_teaching_order() {
        let slugs: Vec<_> = SECTIONS[0].lessons.iter().map(|l| l.slug).collect();
        assert_eq!(
            slugs,
            [
                "what-is-cryptography",
                "what-it-protects",
                "encoding-encryption-hashing",
                "history-before-computers",
                "secret-writing-in-india",
                "history-modern",
                "what-makes-a-cipher-strong",
                "map-of-modern-cryptography",
            ]
        );
    }

    #[test]
    fn find_returns_position_or_none() {
        assert_eq!(find("introduction", "what-it-protects").unwrap().1, 1);
        assert!(find("introduction", "nope").is_none());
        assert!(find("nope", "what-it-protects").is_none());
    }

    #[test]
    fn every_lesson_is_complete() {
        for lesson in SECTIONS.iter().flat_map(|s| s.lessons) {
            for heading in ["## Check yourself", "## Sources"] {
                assert!(
                    lesson.body.contains(heading),
                    "{} lacks {heading}",
                    lesson.slug
                );
            }
            assert_eq!(
                lesson.body.matches("<details>").count(),
                3,
                "{}",
                lesson.slug
            );
        }
    }

    #[test]
    fn links_between_lessons_resolve() {
        for lesson in SECTIONS.iter().flat_map(|s| s.lessons) {
            for link in lesson.body.split("](/learn/").skip(1) {
                let path = link.split(')').next().unwrap();
                let (section, slug) = path.split_once('/').unwrap();
                assert!(
                    find(section, slug).is_some(),
                    "{}: /learn/{path}",
                    lesson.slug
                );
            }
        }
    }
}
