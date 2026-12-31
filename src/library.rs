//! Every algorithm on the `/algorithms` pages, described once.

use crate::{
    algorithms::{
        hand::{
            affine_cipher::AffineCipher, atbash::Atbash, base::Cipher, caesar_cipher::CaesarCipher,
        },
        number_theory::{inverse, signed},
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
    /// The method in a few sentences, for a reader who knows no algebra.
    pub how: &'static str,
    /// The sum that encrypts, where x is the number of the plain letter.
    pub encrypts: &'static str,
    /// The sum that decrypts, where y is the number of the secret letter.
    pub decrypts: &'static str,
    /// Works out one letter's number: what to write down, and the total before `mod 26`.
    pub sum: fn(&[u8], i32, bool) -> (String, i32),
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

    /// The sum for the first letter of `text`, if it has one from A to Z.
    pub fn working(&self, key: &[u8], text: &str, decrypt: bool) -> Option<String> {
        let letter = text
            .chars()
            .find(char::is_ascii_alphabetic)?
            .to_ascii_uppercase();
        let number = i32::from(letter as u8 - b'A');
        let (sum, total) = (self.sum)(key, number, decrypt);
        let found = total.rem_euclid(26);
        let turns = if found == total {
            String::new()
        } else {
            format!(". {} mod 26 = {found}", signed(total))
        };
        let result = char::from(b'A' + found as u8);
        Some(format!("{letter} is {number}. {sum}{turns}: {result}."))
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
        possible_keys: "26 shifts, but shift 0 changes nothing",
        how: "Number the letters from A = 0 to Z = 25. Add the key to encrypt, and take it away to decrypt. After Z, start again at A. This is the affine cipher with a = 1.",
        encrypts: "(x + key) mod 26",
        decrypts: "(y − key) mod 26",
        sum: |key, letter, decrypt| {
            let key = i32::from(key[0]);
            let (sign, total) = if decrypt {
                ('−', letter - key)
            } else {
                ('+', letter + key)
            };
            (format!("{letter} {sign} {key} = {}", signed(total)), total)
        },
        status: Status::Broken,
        breaks: "Try the 25 shifts that change something, and see which result makes sense.",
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
        possible_keys: "No key: the alphabet is always the same",
        how: "Number the letters from A = 0 to Z = 25. Take each number away from 25. Doing it twice brings the letter back, so encrypting and decrypting are the same. This is the affine cipher with a = 25 and b = 25.",
        encrypts: "25 − x",
        decrypts: "25 − y",
        sum: |_, letter, _| (format!("25 − {letter} = {}", 25 - letter), 25 - letter),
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
        summary: "Each letter's number is multiplied by a, then b is added, counting round the alphabet.",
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
        how: "Number the letters from A = 0 to Z = 25. To encrypt, multiply by a, add b, and take away whole turns of 26. To decrypt, take away b, then multiply by the inverse of a: the number that undoes a. The key a must share no divisor with 26 except 1. Otherwise different letters would be written the same way.",
        encrypts: "(a × x + b) mod 26",
        decrypts: "(inverse of a) × (y − b) mod 26",
        sum: |key, letter, decrypt| {
            let (a, b) = (i32::from(key[0]), i32::from(key[1]));
            if !decrypt {
                let total = a * letter + b;
                return (format!("{a} × {letter} + {b} = {total}"), total);
            }
            let undo = inverse(key[0].into(), 26).expect("every listed a has an inverse") as i32;
            let less = letter - b;
            let total = undo * less;
            let (less, shown) = (signed(less), signed(total));
            (
                format!(
                    "{letter} − {b} = {less}. The inverse of {a} is {undo}. {undo} × {less} = {shown}"
                ),
                total,
            )
        },
        status: Status::Broken,
        breaks: "Try all 312 keys. Or guess two letters: if both guesses are right, they almost always give away a and b.",
        maths: &[
            "modular-arithmetic",
            "greatest-common-divisor",
            "modular-inverse",
            "solving-for-the-key",
        ],
        lesson: "by-hand/replacing-letters",
        sources: &[
            (
                "Wikipedia: Affine cipher",
                "https://en.wikipedia.org/wiki/Affine_cipher",
            ),
            (
                "Handbook of Applied Cryptography, chapter 2: inverses modulo n",
                "https://cacr.uwaterloo.ca/hac/about/chap2.pdf",
            ),
        ],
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

    /// The sum shown under the result ends at the letter that the cipher gives.
    #[test]
    fn the_working_agrees_with_the_cipher() {
        for algorithm in &ALGORITHMS {
            let choices = |place: usize| {
                algorithm
                    .keys
                    .get(place)
                    .map_or(vec![0], |field| field.values.all())
            };
            for a in choices(0) {
                for b in choices(1) {
                    for letter in ALPHABET.chars() {
                        for decrypt in [false, true] {
                            let key = [a, b];
                            let sum = algorithm.working(&key, &letter.to_string(), decrypt);
                            let result = algorithm.run(&key, &letter.to_string(), decrypt);
                            let sum = sum.expect("a letter has a sum");
                            assert!(sum.ends_with(&format!(": {result}.")), "{sum} {result}");
                        }
                    }
                }
            }
        }
        let affine = find("affine").unwrap();
        assert_eq!(
            affine.working(&[5, 8], "मeet", false).unwrap(),
            "E is 4. 5 × 4 + 8 = 28. 28 mod 26 = 2: C."
        );
        assert_eq!(
            affine.working(&[5, 8], "A", true).unwrap(),
            "A is 0. 0 − 8 = −8. The inverse of 5 is 21. 21 × −8 = −168. −168 mod 26 = 14: O."
        );
        assert_eq!(affine.working(&[5, 8], "नमस्ते 🙂", false), None);
    }

    /// The pages say so.
    #[test]
    fn caesar_and_atbash_are_affine_ciphers() {
        let affine = find("affine").unwrap();
        for key in 0..26 {
            assert_eq!(
                affine.run(&[1, key], ALPHABET, false),
                find("caesar").unwrap().run(&[key], ALPHABET, false)
            );
        }
        assert_eq!(
            affine.run(&[25, 25], ALPHABET, false),
            find("atbash").unwrap().run(&[], ALPHABET, false)
        );
    }
}
