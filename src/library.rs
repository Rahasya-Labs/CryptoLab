//! Every algorithm on the `/algorithms` pages, described once.

use crate::{
    algorithms::hand::{
        affine_cipher::AffineCipher, atbash::Atbash, base::Cipher, caesar_cipher::CaesarCipher,
    },
    components::badge::Status,
};

/// One number the reader chooses before running a cipher.
pub struct KeyField {
    /// Names the field on the page.
    pub id: &'static str,
    pub label: &'static str,
    pub start: u8,
    pub values: Values,
}

#[derive(Clone, Copy)]
pub enum Values {
    /// Any number from 0 to this one.
    UpTo(u8),
    /// Only these.
    Only(&'static [u8]),
}

impl Values {
    #[cfg(test)]
    pub fn all(self) -> Vec<u8> {
        match self {
            Self::UpTo(max) => (0..=max).collect(),
            Self::Only(values) => values.to_vec(),
        }
    }
}

pub struct Algorithm {
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub kind: &'static str,
    /// The heading it is listed under.
    pub family: &'static str,
    /// The numbers the cipher needs, in the order [`Algorithm::cipher`] takes them.
    pub keys: &'static [KeyField],
    pub possible_keys: &'static str,
    pub status: Status,
    /// How it is broken, in one sentence.
    pub breaks: &'static str,
    /// The concept pages it rests on, by slug.
    pub maths: &'static [&'static str],
    /// The lesson that teaches it, as `section/slug`.
    pub lesson: &'static str,
    /// Title and address.
    pub sources: &'static [(&'static str, &'static str)],
    /// Builds the cipher from one number for each of [`Algorithm::keys`].
    pub cipher: fn(&[u8]) -> Box<dyn Cipher>,
}

/// One idea from mathematics, with a page of its own.
pub struct Concept {
    pub slug: &'static str,
    pub name: &'static str,
    /// HTML with demo markers, made by `build.rs` from `content/maths/<slug>.md`.
    pub body: &'static str,
}

macro_rules! concept {
    ($slug:literal, $name:literal) => {
        Concept {
            slug: $slug,
            name: $name,
            body: include_str!(concat!(env!("OUT_DIR"), "/maths/", $slug, ".html")),
        }
    };
}

/// In reading order.
pub static CONCEPTS: [Concept; 4] = [
    concept!("modular-arithmetic", "Modular arithmetic"),
    concept!("greatest-common-divisor", "Greatest common divisor"),
    concept!("modular-inverse", "Modular inverse"),
    concept!("solving-for-the-key", "Solving for the key"),
];

pub fn find_concept(slug: &str) -> Option<&'static Concept> {
    CONCEPTS.iter().find(|concept| concept.slug == slug)
}

/// The concept pages whose names hold `query`.
pub fn concepts(query: &str) -> Vec<&'static Concept> {
    let query = query.trim().to_lowercase();
    CONCEPTS
        .iter()
        .filter(|concept| concept.name.to_lowercase().contains(&query))
        .collect()
}

pub const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

impl Algorithm {
    pub fn starting_key(&self) -> Vec<u8> {
        self.keys.iter().map(|field| field.start).collect()
    }

    pub fn run(&self, key: &[u8], text: &str, decrypt: bool) -> String {
        let cipher = (self.cipher)(key);
        if decrypt {
            cipher.decrypt(text)
        } else {
            cipher.encrypt(text)
        }
    }
}

pub static ALGORITHMS: [Algorithm; 3] = [
    Algorithm {
        slug: "caesar",
        name: "Caesar cipher",
        summary: "Every letter moves the same number of places along the alphabet.",
        kind: "Substitution cipher",
        family: "Substitution",
        keys: &[KeyField {
            id: "caesar-key",
            label: "Key",
            start: 3,
            values: Values::UpTo(25),
        }],
        possible_keys: "25 useful shifts",
        status: Status::Broken,
        breaks: "Try all 25 shifts and read which one makes sense.",
        maths: &["modular-arithmetic"],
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
        cipher: |key| Box::new(CaesarCipher { key: key[0] }),
    },
    Algorithm {
        slug: "atbash",
        name: "Atbash",
        summary: "The alphabet is written backwards: A as Z, B as Y, and so on.",
        kind: "Substitution cipher",
        family: "Substitution",
        keys: &[],
        possible_keys: "No key: there is only one alphabet",
        status: Status::Broken,
        breaks: "Anyone who knows the method can read every message.",
        maths: &["modular-arithmetic"],
        lesson: "by-hand/replacing-letters",
        sources: &[("Wikipedia: Atbash", "https://en.wikipedia.org/wiki/Atbash")],
        cipher: |_| Box::new(Atbash {}),
    },
    Algorithm {
        slug: "affine",
        name: "Affine cipher",
        summary: "Each letter's number is multiplied by a, then b is added.",
        kind: "Substitution cipher",
        family: "Substitution",
        keys: &[
            KeyField {
                id: "affine-a",
                label: "Key a",
                start: 5,
                // Only numbers that share no factor with 26 can be undone.
                values: Values::Only(&[1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25]),
            },
            KeyField {
                id: "affine-b",
                label: "Key b",
                start: 8,
                values: Values::UpTo(25),
            },
        ],
        possible_keys: "312 keys: 12 choices for a, 26 for b",
        status: Status::Broken,
        breaks: "Two letters guessed correctly are enough to work out both numbers.",
        maths: &[
            "modular-arithmetic",
            "greatest-common-divisor",
            "modular-inverse",
            "solving-for-the-key",
        ],
        lesson: "by-hand/replacing-letters",
        sources: &[(
            "Wikipedia: Affine cipher",
            "https://en.wikipedia.org/wiki/Affine_cipher",
        )],
        cipher: |key| {
            Box::new(AffineCipher {
                a: key[0],
                b: key[1],
                m: 26,
            })
        },
    },
];

/// What the address of an algorithm page shows: a slug, or `compare`.
/// `/algorithms` and `/maths` on their own show their first page.
pub fn shown(path: &str) -> &str {
    match path.trim_end_matches('/').rsplit('/').next() {
        Some("algorithms") | None => ALGORITHMS[0].slug,
        Some("maths") => CONCEPTS[0].slug,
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
    use crate::lessons::{
        SECTIONS,
        body::{Block, parse_body},
    };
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
            let cipher = (algorithm.cipher)(&algorithm.starting_key());
            let secret = cipher.encrypt(message);
            assert_ne!(secret, message, "{}", algorithm.slug);
            assert_eq!(cipher.decrypt(&secret), message, "{}", algorithm.slug);
        }
    }

    #[test]
    fn running_a_cipher_both_ways() {
        let caesar = find("caesar").unwrap();
        assert_eq!(
            caesar.run(&[3], ALPHABET, false),
            "DEFGHIJKLMNOPQRSTUVWXYZABC"
        );
        assert_eq!(caesar.run(&[3], "Phhw ph", true), "Meet me");
        assert_eq!(caesar.run(&[3], "", false), "");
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
        assert_eq!(
            names(""),
            [("Substitution", vec!["caesar", "atbash", "affine"])]
        );
        assert_eq!(names("  ATB "), [("Substitution", vec!["atbash"])]);
        assert!(names("rot99").is_empty());
    }

    /// Every key the page can offer works, so none of them can crash it.
    #[test]
    fn every_offered_affine_key_works() {
        let affine = find("affine").unwrap();
        let [a, b] = affine.keys else {
            panic!("affine has two numbers")
        };
        for a in a.values.all() {
            for b in b.values.all() {
                let secret = affine.run(&[a, b], "Namaste", false);
                assert_eq!(affine.run(&[a, b], &secret, true), "Namaste", "a={a} b={b}");
            }
        }
        assert_eq!(a.values.all().len() * b.values.all().len(), 312);
    }

    #[test]
    fn every_concept_page_is_complete_and_published() {
        let script = include_str!("../.github/build-pages.sh");
        for (place, concept) in CONCEPTS.iter().enumerate() {
            assert!(CONCEPTS[..place].iter().all(|c| c.slug != concept.slug));
            assert!(
                find(concept.slug).is_none(),
                "an algorithm has the same name"
            );
            let blocks = parse_body(concept.body).expect(concept.slug);
            assert!(blocks.iter().any(|b| matches!(b, Block::Demo(_))));
            for part in ["Check yourself", "Sources"] {
                assert!(concept.body.contains(part), "{}: {part}", concept.slug);
            }
            assert!(
                script.contains("content/maths/"),
                "publish the concept pages"
            );
        }
        for algorithm in &ALGORITHMS {
            for slug in algorithm.maths {
                assert!(find_concept(slug).is_some(), "{slug}");
            }
        }
        assert_eq!(shown("/CryptoLab/maths/modular-inverse"), "modular-inverse");
    }

    #[test]
    fn links_to_mathematics_lead_to_a_page() {
        assert_eq!(shown("/maths"), "modular-arithmetic");
        let lessons = SECTIONS.iter().flat_map(|s| s.lessons).map(|l| l.body);
        let mut links = 0;
        for body in CONCEPTS.iter().map(|c| c.body).chain(lessons) {
            for target in body.split("href=\"/maths/").skip(1) {
                let slug = target.split('"').next().unwrap();
                assert!(find_concept(slug).is_some(), "{slug}");
                links += 1;
            }
        }
        assert!(links >= 3, "the lessons and pages point to the mathematics");
    }
}
