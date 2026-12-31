//! Every algorithm on the `/algorithms` pages, described once.

use crate::{
    algorithms::hand::{atbash::Atbash, base::Cipher, caesar_cipher::CaesarCipher},
    components::badge::Status,
};

/// What the reader chooses before running a cipher.
#[derive(Clone, Copy)]
pub enum Key {
    None,
    /// A number of places from 0 to 25.
    /// `id` names the slider on the page.
    Shift {
        id: &'static str,
        start: u8,
    },
}

pub struct Algorithm {
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub kind: &'static str,
    /// The heading it is listed under.
    pub family: &'static str,
    pub key: Key,
    pub possible_keys: &'static str,
    pub status: Status,
    /// How it is broken, in one sentence.
    pub breaks: &'static str,
    /// The lesson that teaches it, as `section/slug`.
    pub lesson: &'static str,
    /// Title and address.
    pub sources: &'static [(&'static str, &'static str)],
    /// Builds the cipher for a key. A cipher without a key ignores it.
    pub cipher: fn(u8) -> Box<dyn Cipher>,
}

pub const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

impl Algorithm {
    pub fn run(&self, key: u8, text: &str, decrypt: bool) -> String {
        let cipher = (self.cipher)(key);
        if decrypt {
            cipher.decrypt(text)
        } else {
            cipher.encrypt(text)
        }
    }
}

pub static ALGORITHMS: [Algorithm; 2] = [
    Algorithm {
        slug: "caesar",
        name: "Caesar cipher",
        summary: "Every letter moves the same number of places along the alphabet.",
        kind: "Substitution cipher",
        family: "Substitution",
        key: Key::Shift {
            id: "caesar-key",
            start: 3,
        },
        possible_keys: "25 useful shifts",
        status: Status::Broken,
        breaks: "Try all 25 shifts and read which one makes sense.",
        lesson: "by-hand/replacing-letters",
        sources: &[
            (
                "Suetonius: Life of Julius Caesar, chapter 56",
                "https://www.gutenberg.org/ebooks/6400",
            ),
            (
                "Wikipedia: Caesar cipher",
                "https://en.wikipedia.org/wiki/Caesar_cipher",
            ),
        ],
        cipher: |key| Box::new(CaesarCipher { key }),
    },
    Algorithm {
        slug: "atbash",
        name: "Atbash",
        summary: "The alphabet is written backwards: A as Z, B as Y, and so on.",
        kind: "Substitution cipher",
        family: "Substitution",
        key: Key::None,
        possible_keys: "No key: there is only one alphabet",
        status: Status::Broken,
        breaks: "Anyone who knows the method can read every message.",
        lesson: "by-hand/replacing-letters",
        sources: &[("Wikipedia: Atbash", "https://en.wikipedia.org/wiki/Atbash")],
        cipher: |_| Box::new(Atbash {}),
    },
];

/// What the address of an algorithm page shows: a slug, or `compare`.
/// `/algorithms` on its own shows the first algorithm.
pub fn shown(path: &str) -> &str {
    match path.trim_end_matches('/').rsplit('/').next() {
        Some("algorithms") | None => ALGORITHMS[0].slug,
        Some(name) => name,
    }
}

/// The algorithms whose names hold `query`, family by family in the order listed.
pub fn families(query: &str) -> Vec<(&'static str, Vec<&'static Algorithm>)> {
    let query = query.trim().to_lowercase();
    let mut families: Vec<(&str, Vec<&Algorithm>)> = Vec::new();
    for algorithm in &ALGORITHMS {
        if !algorithm.name.to_lowercase().contains(&query) {
            continue;
        }
        match families
            .iter_mut()
            .find(|(family, _)| *family == algorithm.family)
        {
            Some((_, found)) => found.push(algorithm),
            None => families.push((algorithm.family, vec![algorithm])),
        }
    }
    families
}

pub fn find(slug: &str) -> Option<&'static Algorithm> {
    ALGORITHMS.iter().find(|algorithm| algorithm.slug == slug)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn slugs_are_unique_and_found() {
        for (place, algorithm) in ALGORITHMS.iter().enumerate() {
            assert!(ALGORITHMS[..place].iter().all(|a| a.slug != algorithm.slug));
            assert_ne!(
                algorithm.slug, "compare",
                "that address is the compare page"
            );
            assert_eq!(find(algorithm.slug).map(|a| a.name), Some(algorithm.name));
        }
        assert!(find("rot99").is_none());
    }

    #[test]
    fn every_entry_has_a_lesson_and_sources() {
        for algorithm in &ALGORITHMS {
            let lesson = format!("content/{}.md", algorithm.lesson);
            assert!(Path::new(&lesson).exists(), "{lesson}");
            assert!(!algorithm.sources.is_empty(), "{}", algorithm.slug);
            for (_, address) in algorithm.sources {
                assert!(address.starts_with("https://"), "{address}");
            }
        }
    }

    #[test]
    fn every_cipher_gives_the_message_back() {
        let message = "Namaste, Duniya! नमस्ते 🙂";
        for algorithm in &ALGORITHMS {
            let key = match algorithm.key {
                Key::Shift { start, .. } => start,
                Key::None => 0,
            };
            let cipher = (algorithm.cipher)(key);
            let secret = cipher.encrypt(message);
            assert_ne!(secret, message, "{}", algorithm.slug);
            assert_eq!(cipher.decrypt(&secret), message, "{}", algorithm.slug);
        }
    }

    #[test]
    fn running_a_cipher_both_ways() {
        let caesar = find("caesar").unwrap();
        assert_eq!(caesar.run(3, ALPHABET, false), "DEFGHIJKLMNOPQRSTUVWXYZABC");
        assert_eq!(caesar.run(3, "Phhw ph", true), "Meet me");
        assert_eq!(caesar.run(3, "", false), "");
    }

    /// Pages has no fallback, so each address needs its own file.
    #[test]
    fn every_algorithm_is_published() {
        let script = include_str!("../.github/build-pages.sh");
        let words: Vec<&str> = script.split([' ', '(', ')', '\n']).collect();
        for name in ALGORITHMS.iter().map(|a| a.slug).chain(["compare"]) {
            let address = format!("algorithms/{name}");
            assert!(words.contains(&address.as_str()), "{address}");
        }
        assert!(words.contains(&"algorithms"));
    }

    #[test]
    fn the_address_says_which_page_is_shown() {
        assert_eq!(shown("/algorithms"), "caesar");
        assert_eq!(shown("/CryptoLab/algorithms/"), "caesar");
        assert_eq!(shown("/algorithms/atbash"), "atbash");
        assert_eq!(shown("/CryptoLab/algorithms/compare"), "compare");
    }

    #[test]
    fn searching_keeps_the_families() {
        let names = |query: &str| -> Vec<(&str, Vec<&str>)> {
            families(query)
                .into_iter()
                .map(|(family, found)| (family, found.iter().map(|a| a.slug).collect()))
                .collect()
        };
        assert_eq!(names(""), [("Substitution", vec!["caesar", "atbash"])]);
        assert_eq!(names("  ATB "), [("Substitution", vec!["atbash"])]);
        assert!(names("rot99").is_empty());
    }
}
