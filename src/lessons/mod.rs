//! The catalogue of lessons, in teaching order.

pub mod body;
pub mod history;
#[cfg(test)]
mod markdown;

pub struct Lesson {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    /// HTML with demo markers, made by `build.rs` from `content/<section>/<slug>.md`.
    pub body: &'static str,
}

pub struct Section {
    pub slug: &'static str,
    pub title: &'static str,
    pub lessons: &'static [Lesson],
}

pub static SECTIONS: &[Section] = &[
    Section {
        slug: "introduction",
        title: "Introduction to cryptography",
        lessons: &[
            Lesson {
                slug: "what-is-cryptography",
                title: "What is cryptography?",
                summary: "One private message, a key, and someone listening in.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/what-is-cryptography.html"
                )),
            },
            Lesson {
                slug: "what-it-protects",
                title: "What does it protect?",
                summary: "Four promises cryptography can make, and what it cannot do.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/what-it-protects.html"
                )),
            },
            Lesson {
                slug: "encoding-encryption-hashing",
                title: "Encoding, encryption, hashing and hiding",
                summary: "Four things that look alike and do very different jobs.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/encoding-encryption-hashing.html"
                )),
            },
            Lesson {
                slug: "history-before-computers",
                title: "Secret writing before computers",
                summary: "From ancient Egypt and India to the telegraph.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/history-before-computers.html"
                )),
            },
            Lesson {
                slug: "secret-writing-in-india",
                title: "Secret writing in India",
                summary: "From a warning in the Mahabharata to a proof from Kanpur.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/secret-writing-in-india.html"
                )),
            },
            Lesson {
                slug: "history-modern",
                title: "From machines to the internet",
                summary: "How codebreaking became engineering, then public science.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/history-modern.html"
                )),
            },
            Lesson {
                slug: "what-makes-a-cipher-strong",
                title: "What makes a cipher strong?",
                summary: "Why the key should be the only secret.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/what-makes-a-cipher-strong.html"
                )),
            },
            Lesson {
                slug: "map-of-modern-cryptography",
                title: "A map of modern cryptography",
                summary: "The main tools, and how they work together.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/introduction/map-of-modern-cryptography.html"
                )),
            },
        ],
    },
    Section {
        slug: "by-hand",
        title: "Secret writing by hand",
        lessons: &[
            Lesson {
                slug: "hiding-a-message",
                title: "Hiding a message",
                summary: "Wax, lemon juice and first letters: secrets that nobody notices.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/hiding-a-message.html")),
            },
            Lesson {
                slug: "rod-and-fence",
                title: "Moving letters: the rod and the fence",
                summary: "Two simple ways to scramble a message, and why they fail.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/rod-and-fence.html")),
            },
            Lesson {
                slug: "columns",
                title: "Moving letters by keyword",
                summary: "One word gives many more keys, but still leaves patterns.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/columns.html")),
            },
            Lesson {
                slug: "horse-verse",
                title: "A verse that rearranges itself",
                summary: "A Sanskrit poem that a chess horse turns into another.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/horse-verse.html")),
            },
            Lesson {
                slug: "replacing-letters",
                title: "Replacing letters",
                summary: "Mixed alphabets, torches, and more keys than anyone could try.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/replacing-letters.html")),
            },
            Lesson {
                slug: "breaking-by-counting",
                title: "Breaking it by counting",
                summary: "Break a real ciphertext yourself, with al-Kindi’s method.",
                body: include_str!(concat!(
                    env!("OUT_DIR"),
                    "/by-hand/breaking-by-counting.html"
                )),
            },
            Lesson {
                slug: "hiding-the-counts",
                title: "Hiding the counts",
                summary: "Eleven disguises for one letter, and a queen’s lost letters.",
                body: include_str!(concat!(env!("OUT_DIR"), "/by-hand/hiding-the-counts.html")),
            },
        ],
    },
];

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
    fn by_hand_lessons_are_in_teaching_order() {
        assert_eq!(SECTIONS[1].slug, "by-hand");
        let slugs: Vec<_> = SECTIONS[1].lessons.iter().map(|l| l.slug).collect();
        assert_eq!(
            slugs,
            [
                "hiding-a-message",
                "rod-and-fence",
                "columns",
                "horse-verse",
                "replacing-letters",
                "breaking-by-counting",
                "hiding-the-counts",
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
            for heading in ["<h2 id=\"check-yourself\">", "<h2 id=\"sources\">"] {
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
            for link in lesson.body.split("href=\"/learn/").skip(1) {
                let path = link.split('"').next().unwrap();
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
