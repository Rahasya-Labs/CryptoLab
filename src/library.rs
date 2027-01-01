//! Every algorithm on the `/algorithms` pages, described once.

use crate::{
    algorithms::{
        hand::{
            affine_cipher::AffineCipher, atbash::Atbash, base::Cipher, caesar_cipher::CaesarCipher,
            columnar::ColumnarCipher, des::DesCipher, hill_cipher::HillCipher,
            rail_fence::RailFenceCipher, vigenere::VigenereCipher,
        },
        number_theory::{gcd, inverse, signed},
        transposition::letters,
    },
    components::badge::Status,
};

/// One part of the key, which the reader chooses before running a cipher.
pub struct KeyField {
    /// Names the field on the page.
    pub id: &'static str,
    pub label: &'static str,
    pub values: Values,
}

/// What a part of the key can be, and what it is at first.
#[derive(Clone, Copy)]
pub enum Values {
    /// Any number from `min` to `max`.
    Range { start: u8, min: u8, max: u8 },
    /// Only these.
    Only { start: u8, choices: &'static [u8] },
    /// One number from 0 to 25 in a grid that is two wide.
    Cell(u8),
    /// A word. Only its letters A to Z count.
    Word(&'static str),
    /// 16 hex digits: 8 bytes.
    Hex(&'static str),
}

impl Values {
    #[cfg(test)]
    pub fn all(self) -> Vec<u8> {
        match self {
            Self::Range { min, max, .. } => (min..=max).collect(),
            Self::Only { choices, .. } => choices.to_vec(),
            Self::Cell(_) => (0..26).collect(),
            Self::Word(_) | Self::Hex(_) => panic!("too many to list"),
        }
    }
}

/// The numbers of the letters in a keyword, from A = 0.
pub fn word(keyword: &str) -> Vec<u8> {
    letters(keyword).iter().map(|&c| c as u8 - b'A').collect()
}

fn letter(number: i32) -> char {
    char::from(b'A' + number.rem_euclid(26) as u8)
}

fn keyword(key: &[u8]) -> String {
    key.iter().map(|&number| letter(number.into())).collect()
}

/// The picture that shows how an algorithm treats the message.
#[derive(Clone, Copy, PartialEq)]
pub enum Picture {
    /// The alphabet, with what each letter is written as.
    Alphabet,
    /// Each letter of the message, the key letter it meets, and the result.
    KeyLetters,
    /// The message in pairs, with the result.
    Pairs,
    /// A zigzag that is read rail by rail.
    Rails,
    /// Rows under a keyword that are read column by column.
    Columns,
    /// Nothing beside the result: the story below it has pictures of its own.
    Story,
}

pub struct Algorithm {
    pub slug: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub kind: &'static str,
    /// The heading it is listed under.
    pub family: &'static str,
    /// The parts of the key, in the order [`Algorithm::cipher`] takes them. A word is
    /// one number for each of its letters.
    pub keys: &'static [KeyField],
    pub possible_keys: &'static str,
    /// The method in a few sentences, for a reader who knows no algebra.
    pub how: &'static str,
    /// The sum that encrypts, where x is the number of the plain letter.
    pub encrypts: &'static str,
    /// The sum that decrypts, where y is the number of the secret letter.
    pub decrypts: &'static str,
    pub picture: Picture,
    /// Works through the start of a message. `None` when there is nothing to work out.
    pub work: fn(&[u8], &str, bool) -> Option<String>,
    /// Why this key and message cannot be used. The cipher itself would stop the program.
    pub refuse: fn(&[u8], &str, bool) -> Option<&'static str>,
    pub status: Status,
    /// How it is broken, in one sentence.
    pub breaks: &'static str,
    /// The concept pages it rests on, by slug.
    pub maths: &'static [&'static str],
    /// The lesson that teaches it, as `section/slug`.
    pub lesson: &'static str,
    /// Title and address.
    pub sources: &'static [(&'static str, &'static str)],
    /// A longer explanation under the workbench, for an algorithm with many parts: HTML with
    /// demo markers, made by `build.rs` from `content/algorithms/<slug>.md`.
    pub story: Option<&'static str>,
    /// Builds the cipher from the numbers of [`Algorithm::keys`].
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
    #[cfg(test)]
    pub fn starting_key(&self) -> Vec<u8> {
        let start = |field: &KeyField| match field.values {
            Values::Range { start, .. } | Values::Only { start, .. } | Values::Cell(start) => {
                vec![start]
            }
            Values::Word(start) => word(start),
            Values::Hex(start) => hex_key(start),
        };
        self.keys.iter().flat_map(start).collect()
    }

    /// What to tell the reader when this key and message cannot be used.
    pub fn problem(&self, key: &[u8], text: &str, decrypt: bool) -> Option<&'static str> {
        (self.refuse)(key, text, decrypt)
    }

    /// The result, or nothing when there is a [`Algorithm::problem`].
    pub fn run(&self, key: &[u8], text: &str, decrypt: bool) -> String {
        if self.problem(key, text, decrypt).is_some() {
            return String::new();
        }
        let cipher = (self.cipher)(key);
        if decrypt {
            cipher.decrypt(text)
        } else {
            cipher.encrypt(text)
        }
    }

    /// The sum for the first letters of `text`, if it has any from A to Z.
    pub fn working(&self, key: &[u8], text: &str, decrypt: bool) -> Option<String> {
        if self.problem(key, text, decrypt).is_some() {
            return None;
        }
        (self.work)(key, text, decrypt)
    }

    /// For each letter of the message: the letter, its key letter if the cipher has them,
    /// and what it is written as.
    pub fn stacks(&self, key: &[u8], text: &str, decrypt: bool) -> Vec<String> {
        let result = letters(&self.run(key, text, decrypt));
        let text = letters(text);
        let (plain, secret) = if decrypt {
            (result, text)
        } else {
            (text, result)
        };
        // Only a block cipher writes more letters than it was given, and it adds X.
        let plain = plain.into_iter().chain(std::iter::repeat('X'));
        let with_key = self.picture == Picture::KeyLetters;
        plain
            .zip(secret)
            .enumerate()
            .map(|(place, (plain, secret))| {
                let middle = with_key.then(|| letter(key[place % key.len()].into()));
                [Some(plain), middle, Some(secret)]
                    .into_iter()
                    .flatten()
                    .collect()
            })
            .collect()
    }
}

/// The number of a letter in words, and `mod 26` when a total needs it.
fn finish(sum: &str, total: i32) -> String {
    let found = total.rem_euclid(26);
    if found == total {
        format!("{sum} = {total}: {}.", letter(found))
    } else {
        let total = signed(total);
        format!(
            "{sum} = {total}. {total} mod 26 = {found}: {}.",
            letter(found)
        )
    }
}

/// Works out the first letter of `text`. `sum` gets its number, and gives what to write
/// before the last equals sign, with the total.
fn first_letter(text: &str, sum: impl Fn(i32) -> (String, i32)) -> Option<String> {
    let first = *letters(text).first()?;
    let number = i32::from(first as u8 - b'A');
    let (sum, total) = sum(number);
    Some(format!("{first} is {number}. {}", finish(&sum, total)))
}

/// A sum that adds the key to encrypt and takes it away to decrypt.
fn shifted(number: i32, key: u8, decrypt: bool) -> (String, i32) {
    let key = i32::from(key);
    if decrypt {
        (format!("{number} − {key}"), number - key)
    } else {
        (format!("{number} + {key}"), number + key)
    }
}

fn anything_goes(_: &[u8], _: &str, _: bool) -> Option<&'static str> {
    None
}

fn needs_a_word(key: &[u8], _: &str, _: bool) -> Option<&'static str> {
    key.is_empty()
        .then_some("The keyword needs at least one letter from A to Z.")
}

/// The determinant of a two by two grid, from 0 to 25.
fn determinant(key: &[u8]) -> u32 {
    let [p, q, r, s] = [0, 1, 2, 3].map(|place| i32::from(key[place]));
    (p * s - q * r).rem_euclid(26) as u32
}

fn needs_a_usable_grid(key: &[u8], text: &str, decrypt: bool) -> Option<&'static str> {
    if gcd(26, determinant(key)) != 1 {
        return Some(
            "This grid cannot be undone, so it cannot be a key. Multiply its corners: top left × bottom right, minus top right × bottom left. The answer must be odd, and not 13 or a multiple of it.",
        );
    }
    (decrypt && letters(text).len() % 2 == 1).then_some(
        "A message written with this cipher always has an even number of letters. One is missing, or there is one too many.",
    )
}

/// The first two letters, each multiplied by one column of the grid.
fn first_pair(key: &[u8], text: &str, decrypt: bool) -> Option<String> {
    let mut pair = letters(text);
    pair.truncate(2);
    let first = *pair.first()?;
    let second = pair.get(1).copied().unwrap_or('X');
    let (x, y) = (
        i32::from(first as u8 - b'A'),
        i32::from(second as u8 - b'A'),
    );
    let mut words = format!("{first} is {x} and {second} is {y}. ");
    let mut grid = [0, 1, 2, 3].map(|place| i32::from(key[place]));
    if decrypt {
        let undo = inverse(determinant(key), 26)? as i32;
        let [p, q, r, s] = grid;
        grid = [s, -q, -r, p].map(|cell| (undo * cell).rem_euclid(26));
        let [p, q, r, s] = grid;
        words += &format!("The grid that undoes the key is {p}, {q} above {r}, {s}. ");
    }
    let column = |top: i32, bottom: i32| {
        finish(
            &format!("{x} × {top} + {y} × {bottom}"),
            x * top + y * bottom,
        )
    };
    let [p, q, r, s] = grid;
    Some(format!("{words}{} {}", column(p, r), column(q, s)))
}

/// The 8 bytes that 16 hex digits stand for. Empty for anything else.
pub fn hex_key(digits: &str) -> Vec<u8> {
    let digits: Option<Vec<u8>> = digits
        .chars()
        .filter(|sign| !sign.is_whitespace())
        .map(|sign| sign.to_digit(16).map(|digit| digit as u8))
        .collect();
    match digits {
        Some(digits) if digits.len() == 16 => digits
            .chunks(2)
            .map(|pair| pair[0] << 4 | pair[1])
            .collect(),
        _ => Vec::new(),
    }
}

fn des(key: &[u8]) -> Option<DesCipher> {
    let key = u64::from_be_bytes(key.try_into().ok()?);
    Some(DesCipher { key })
}

/// The owner's code stops the program on hex that it cannot read, so check it first.
fn des_cannot_run(key: &[u8], text: &str, decrypt: bool) -> Option<&'static str> {
    let Some(des) = des(key) else {
        return Some("The key needs exactly 16 digits, each from 0 to 9 or A to F.");
    };
    if !decrypt {
        return None;
    }
    if text.is_empty()
        || !text.len().is_multiple_of(16)
        || !text.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Some(
            "To decrypt, paste an encrypted result into the message box. It is written in hex, in groups of 16 digits, without spaces.",
        );
    }
    let bytes: Vec<u8> = (0..text.len())
        .step_by(16)
        .filter_map(|start| u64::from_str_radix(&text[start..start + 16], 16).ok())
        .flat_map(|block| des.decrypt_block(block).to_be_bytes())
        .collect();
    let padding = usize::from(*bytes.last()?);
    let whole = (1..=8).contains(&padding) && {
        let (message, filling) = bytes.split_at(bytes.len() - padding);
        filling.iter().all(|&byte| usize::from(byte) == padding)
            && std::str::from_utf8(message).is_ok()
    };
    (!whole)
        .then_some("That does not decrypt to text. The key is wrong, or the message was changed.")
}

pub static ALGORITHMS: [Algorithm; 8] = [
    Algorithm {
        slug: "caesar",
        name: "Caesar cipher",
        summary: "Every letter moves the same number of places along the alphabet.",
        kind: "Substitution cipher",
        family: "Substitution",
        keys: &[KeyField {
            id: "caesar-key",
            label: "Key",
            values: Values::Range {
                start: 3,
                min: 0,
                max: 25,
            },
        }],
        possible_keys: "26 shifts, but shift 0 changes nothing",
        how: "Number the letters from A = 0 to Z = 25. Add the key to encrypt, and take it away to decrypt. After Z, start again at A. This is the affine cipher with a = 1.",
        encrypts: "(x + key) mod 26",
        decrypts: "(y − key) mod 26",
        picture: Picture::Alphabet,
        work: |key, text, decrypt| first_letter(text, |x| shifted(x, key[0], decrypt)),
        refuse: anything_goes,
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
        story: None,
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
        picture: Picture::Alphabet,
        work: |_, text, _| first_letter(text, |x| (format!("25 − {x}"), 25 - x)),
        refuse: anything_goes,
        status: Status::Broken,
        breaks: "Anyone who knows the method can read every message.",
        maths: &["modular-arithmetic"],
        lesson: "by-hand/replacing-letters",
        sources: &[("Wikipedia: Atbash", "https://en.wikipedia.org/wiki/Atbash")],
        story: None,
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
                // Only numbers that share no factor with 26 can be undone.
                values: Values::Only {
                    start: 5,
                    choices: &[1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25],
                },
            },
            KeyField {
                id: "affine-b",
                label: "Key b",
                values: Values::Range {
                    start: 8,
                    min: 0,
                    max: 25,
                },
            },
        ],
        possible_keys: "312 keys: 12 choices for a, 26 for b",
        how: "Number the letters from A = 0 to Z = 25. To encrypt, multiply by a, add b, and take away whole turns of 26. To decrypt, take away b, then multiply by the inverse of a: the number that undoes a. The key a must share no divisor with 26 except 1. Otherwise different letters would be written the same way.",
        encrypts: "(a × x + b) mod 26",
        decrypts: "(inverse of a) × (y − b) mod 26",
        picture: Picture::Alphabet,
        work: |key, text, decrypt| {
            let (a, b) = (i32::from(key[0]), i32::from(key[1]));
            first_letter(text, |x| {
                if !decrypt {
                    return (format!("{a} × {x} + {b}"), a * x + b);
                }
                let undo =
                    inverse(key[0].into(), 26).expect("every listed a has an inverse") as i32;
                let less = signed(x - b);
                (
                    format!("{x} − {b} = {less}. The inverse of {a} is {undo}. {undo} × {less}"),
                    undo * (x - b),
                )
            })
        },
        refuse: anything_goes,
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
        story: None,
        cipher: |key| {
            Box::new(AffineCipher {
                a: key[0],
                b: key[1],
                m: 26,
            })
        },
    },
    Algorithm {
        slug: "vigenere",
        name: "Vigenère cipher",
        summary: "A keyword is repeated along the message, and each of its letters gives a different shift.",
        kind: "Substitution with several alphabets",
        family: "Substitution",
        keys: &[KeyField {
            id: "vigenere-key",
            label: "Keyword",
            values: Values::Word("LEMON"),
        }],
        possible_keys: "26 choices for each letter: 11,881,376 keywords of 5 letters",
        how: "Write the keyword again and again under the message. Number the letters from A = 0 to Z = 25. Add each key letter to the letter above it, and start again at A after Z. To decrypt, take the key letters away. Each key letter is a Caesar cipher of its own, so the same letter can be written in several ways.",
        encrypts: "(x + key letter) mod 26",
        decrypts: "(y − key letter) mod 26",
        picture: Picture::KeyLetters,
        work: |key, text, decrypt| {
            first_letter(text, |x| {
                let (sum, total) = shifted(x, key[0], decrypt);
                let first = letter(key[0].into());
                (
                    format!("The first key letter, {first}, is {}. {sum}", key[0]),
                    total,
                )
            })
        },
        refuse: needs_a_word,
        status: Status::Broken,
        breaks: "The keyword repeats. Find its length, and the message falls apart into Caesar ciphers, which counting letters breaks. Friedrich Kasiski published this in 1863.",
        maths: &["modular-arithmetic"],
        lesson: "by-hand/hiding-the-counts",
        sources: &[(
            "Wikipedia: Vigenère cipher",
            "https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher",
        )],
        story: None,
        cipher: |key| Box::new(VigenereCipher { key: keyword(key) }),
    },
    Algorithm {
        slug: "hill",
        name: "Hill cipher",
        summary: "Letters are written two at a time, by multiplying each pair by a grid of numbers.",
        kind: "Substitution, two letters at a time",
        family: "Substitution",
        keys: &[
            KeyField {
                id: "hill-1",
                label: "Top left",
                values: Values::Cell(3),
            },
            KeyField {
                id: "hill-2",
                label: "Top right",
                values: Values::Cell(2),
            },
            KeyField {
                id: "hill-3",
                label: "Bottom left",
                values: Values::Cell(3),
            },
            KeyField {
                id: "hill-4",
                label: "Bottom right",
                values: Values::Cell(5),
            },
        ],
        possible_keys: "157,248 usable grids of two by two. Bigger grids have more",
        how: "Number the letters from A = 0 to Z = 25, and take them in pairs. For the first new letter, multiply the pair by the left column of the grid and add. For the second, use the right column. Take away whole turns of 26. A grid of numbers used like this is called a matrix. To decrypt, do the same with the grid that undoes the key. If one letter is left over, an X is added to it.",
        encrypts: "Each pair × the grid, mod 26",
        decrypts: "Each pair × the grid that undoes it, mod 26",
        picture: Picture::Pairs,
        work: first_pair,
        refuse: needs_a_usable_grid,
        status: Status::Broken,
        breaks: "It only multiplies and adds. If Eve knows a few letters of the message, she can write down equations and solve them for the grid.",
        maths: &[
            "modular-arithmetic",
            "greatest-common-divisor",
            "modular-inverse",
        ],
        lesson: "by-hand/hiding-the-counts",
        sources: &[(
            "Wikipedia: Hill cipher",
            "https://en.wikipedia.org/wiki/Hill_cipher",
        )],
        story: None,
        cipher: |key| {
            Box::new(HillCipher {
                key: key.chunks(2).map(<[u8]>::to_vec).collect(),
            })
        },
    },
    Algorithm {
        slug: "rail-fence",
        name: "Rail fence cipher",
        summary: "The message is written in a zigzag, then read one row at a time.",
        kind: "Transposition cipher: letters move, but do not change",
        family: "Transposition",
        keys: &[KeyField {
            id: "rail-fence-key",
            label: "Rails",
            values: Values::Range {
                start: 3,
                min: 2,
                max: 10,
            },
        }],
        possible_keys: "Fewer than the number of characters in the message",
        how: "Write the message down and up again over a number of rows, called rails. Then read the top rail, the next one, and so on. To decrypt, work out how many characters each rail holds, fill the rails, and read along the zigzag. Spaces and signs move too. With as many rails as characters, nothing moves.",
        encrypts: "Write in a zigzag, read rail by rail",
        decrypts: "Fill rail by rail, read along the zigzag",
        picture: Picture::Rails,
        work: |_, _, _| None,
        refuse: anything_goes,
        status: Status::Broken,
        breaks: "There are so few keys that Eve can try every number of rails.",
        maths: &[],
        lesson: "by-hand/rod-and-fence",
        sources: &[(
            "Wikipedia: Rail fence cipher",
            "https://en.wikipedia.org/wiki/Rail_fence_cipher",
        )],
        story: None,
        cipher: |key| {
            Box::new(RailFenceCipher {
                rails: key[0].into(),
            })
        },
    },
    Algorithm {
        slug: "columnar",
        name: "Columnar transposition",
        summary: "The message is written in rows under a keyword, then read one column at a time.",
        kind: "Transposition cipher: letters move, but do not change",
        family: "Transposition",
        keys: &[KeyField {
            id: "columnar-key",
            label: "Keyword",
            values: Values::Word("ZEBRAS"),
        }],
        possible_keys: "Every order of the columns: 720 orders for 6 columns",
        how: "Write the message in rows as wide as the keyword. Read the columns from top to bottom, in the alphabetical order of the key letters. If a letter appears twice, its left column goes first. To decrypt, fill the columns in the same order and read the rows. Spaces and signs move too.",
        encrypts: "Write in rows, read column by column",
        decrypts: "Fill column by column, read the rows",
        picture: Picture::Columns,
        work: |_, _, _| None,
        refuse: needs_a_word,
        status: Status::Broken,
        breaks: "Eve guesses the number of columns, writes the message out, and moves the columns about until words appear.",
        maths: &[],
        lesson: "by-hand/columns",
        sources: &[(
            "Wikipedia: Transposition cipher",
            "https://en.wikipedia.org/wiki/Transposition_cipher",
        )],
        story: None,
        cipher: |key| Box::new(ColumnarCipher { key: keyword(key) }),
    },
    Algorithm {
        slug: "des",
        name: "DES",
        summary: "The Data Encryption Standard: blocks of 64 bits go through 16 rounds of mixing. Its key is too short, and a machine found one in 56 hours in 1998.",
        kind: "Block cipher: 64 bits at a time",
        family: "Block ciphers",
        keys: &[KeyField {
            id: "des-key",
            label: "Sample key, 16 hex digits",
            values: Values::Hex("133457799BBCDFF1"),
        }],
        possible_keys: "2⁵⁶, about 72 thousand million million",
        how: "The message becomes bytes, and every 8 bytes make a block. Padding fills the last one. Each block is shuffled, cut into two halves, and sent through 16 rounds. A round mixes one half with a part of the key, joins it to the other half, and swaps them. The result is written in hex: the digits 0 to 9 and A to F, each for 4 bits. To decrypt, use the round keys backwards.",
        encrypts: "Shuffle, 16 rounds, swap, shuffle back",
        decrypts: "The same, with the round keys from last to first",
        picture: Picture::Story,
        work: |_, _, _| None,
        refuse: des_cannot_run,
        status: Status::Broken,
        breaks: "Try every key. 56 bits are too few.",
        maths: &[],
        lesson: "introduction/what-makes-a-cipher-strong",
        sources: &[
            (
                "NIST: FIPS 46-3, Data Encryption Standard (withdrawn)",
                "https://csrc.nist.gov/pubs/fips/46-3/final",
            ),
            (
                "J. Orlin Grabbe: The DES Algorithm Illustrated",
                "https://page.math.tu-berlin.de/~kant/teaching/hess/krypto-ws2006/des.htm",
            ),
        ],
        story: Some(include_str!(concat!(
            env!("OUT_DIR"),
            "/algorithms/des.html"
        ))),
        cipher: |key| Box::new(des(key).expect("des_cannot_run checks the key")),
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
        // The slug has no accents, so "vigenere" finds the Vigenère cipher.
        if ![algorithm.name.to_lowercase().as_str(), algorithm.slug]
            .iter()
            .any(|name| name.contains(&query))
        {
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
            // The Hill cipher fills its last block with an X.
            let back = cipher.decrypt(&secret);
            let extra = if algorithm.slug == "hill" { "X" } else { "" };
            assert_eq!(back, format!("{message}{extra}"), "{}", algorithm.slug);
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

    #[test]
    fn des_explains_what_it_cannot_do() {
        let des = find("des").unwrap();
        let key = des.starting_key();
        let secret = des.run(&key, "Namaste", false);
        assert_eq!(secret.len(), 16);
        assert_eq!(des.run(&key, &secret, true), "Namaste");
        for text in ["", "Namaste", "0123", "नमस्ते", "0123456789ABCDEF"] {
            assert!(des.problem(&key, text, true).is_some(), "{text}");
            assert_eq!(des.run(&key, text, true), "");
        }
        for typed in ["", "1334", "133457799BBCDFFG", "न", "133457799BBCDFF10"] {
            assert!(des.problem(&hex_key(typed), "Hi", false).is_some());
        }
        assert_eq!(hex_key("1334 5779 9bbc dff1"), key);
    }

    /// The seven parts that the owner asked for, each with something to try or watch.
    #[test]
    fn the_des_story_is_complete() {
        let story = find("des").unwrap().story.unwrap();
        let titles: Vec<&str> = crate::lessons::body::headings(story)
            .into_iter()
            .map(|(_, title)| title)
            .collect();
        assert_eq!(titles.len(), 9);
        assert_eq!(titles[7..], ["Check yourself", "Sources"]);
        for part in story.split("<h2 ").skip(1).take(7) {
            assert!(part.contains("{{demo:des-"), "{}", &part[..60]);
        }
        assert!(parse_body(story).is_ok());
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
            [
                (
                    "Substitution",
                    vec!["caesar", "atbash", "affine", "vigenere", "hill"]
                ),
                ("Transposition", vec!["rail-fence", "columnar"]),
                ("Block ciphers", vec!["des"])
            ]
        );
        assert_eq!(names("vigenere"), [("Substitution", vec!["vigenere"])]);
        assert_eq!(names("Vigenère"), [("Substitution", vec!["vigenere"])]);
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
        for algorithm in ["caesar", "atbash", "affine"].map(|slug| find(slug).unwrap()) {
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

    /// https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher, Hill_cipher, Rail_fence_cipher
    /// and Transposition_cipher. Hill's grid is turned over, because the code
    /// multiplies a row of letters by it, not a column.
    #[test]
    fn published_examples_through_the_list() {
        for (slug, key, plain, secret) in [
            ("vigenere", word("LEMON"), "ATTACKATDAWN", "LXFOPVEFRNHR"),
            ("hill", vec![3, 2, 3, 5], "HELP", "HIAT"),
            (
                "rail-fence",
                vec![3],
                "WEAREDISCOVEREDFLEEATONCE",
                "WECRLTEERDSOEEFEAOCAIVDEN",
            ),
            (
                "columnar",
                word("ZEBRAS"),
                "WEAREDISCOVEREDFLEEATONCE",
                "EVLNACDTESEAROFODEECWIREE",
            ),
        ] {
            let algorithm = find(slug).unwrap();
            assert_eq!(algorithm.run(&key, plain, false), secret, "{slug}");
            assert_eq!(algorithm.run(&key, secret, true), plain, "{slug}");
        }
    }

    /// The owner's code stops the program on a bad key, so the page must never pass one on.
    #[test]
    fn a_key_that_cannot_work_is_explained() {
        for slug in ["vigenere", "columnar"] {
            let algorithm = find(slug).unwrap();
            for typed in ["", "नमस्ते", "123"] {
                let key = word(typed);
                assert!(algorithm.problem(&key, "Hi", false).is_some());
                assert_eq!(algorithm.run(&key, "Hi", false), "");
                assert_eq!(algorithm.working(&key, "Hi", false), None);
            }
            assert_eq!(algorithm.problem(&word("a"), "Hi", false), None);
        }
        let hill = find("hill").unwrap();
        assert!(hill.problem(&[2, 4, 6, 8], "Hi", false).is_some());
        assert!(hill.problem(&[3, 2, 3, 5], "Hey", true).is_some());
        assert_eq!(hill.run(&[3, 2, 3, 5], "Hey", true), "");
        assert_eq!(hill.problem(&[3, 2, 3, 5], "Hey", false), None);
        assert_eq!(hill.run(&[3, 2, 3, 5], "", true), "");
    }

    /// The page gives this number.
    #[test]
    fn hill_has_157248_keys_and_they_work() {
        let hill = find("hill").unwrap();
        let cells = || 0..26_u8;
        let usable: Vec<[u8; 4]> = cells()
            .flat_map(|p| cells().map(move |q| (p, q)))
            .flat_map(|(p, q)| cells().map(move |r| (p, q, r)))
            .flat_map(|(p, q, r)| cells().map(move |s| [p, q, r, s]))
            .filter(|key| hill.problem(key, "", false).is_none())
            .collect();
        assert_eq!(usable.len(), 157_248);
        for key in usable.iter().step_by(101) {
            let secret = hill.run(key, "Namaste, Om", false);
            assert_eq!(hill.run(key, &secret, true), "Namaste, OmX", "{key:?}");
            for (text, decrypt) in [("Om", false), (secret.as_str(), true)] {
                let result: Vec<char> = hill.run(key, text, decrypt).chars().take(2).collect();
                let working = hill.working(key, text, decrypt).unwrap();
                for letter in result {
                    let letter = letter.to_ascii_uppercase();
                    assert!(working.contains(&format!(": {letter}.")), "{working}");
                }
            }
        }
    }

    #[test]
    fn working_out_vigenere_and_hill() {
        let vigenere = find("vigenere").unwrap();
        assert_eq!(
            vigenere.working(&word("LEMON"), "Meet", false).unwrap(),
            "M is 12. The first key letter, L, is 11. 12 + 11 = 23: X."
        );
        assert_eq!(
            vigenere.working(&word("LEMON"), "Am", true).unwrap(),
            "A is 0. The first key letter, L, is 11. 0 − 11 = −11. −11 mod 26 = 15: P."
        );
        let hill = find("hill").unwrap();
        assert_eq!(
            hill.working(&[3, 2, 3, 5], "HELP", false).unwrap(),
            "H is 7 and E is 4. 7 × 3 + 4 × 3 = 33. 33 mod 26 = 7: H. 7 × 2 + 4 × 5 = 34. 34 mod 26 = 8: I."
        );
        assert_eq!(
            hill.working(&[3, 2, 3, 5], "HI", true).unwrap(),
            "H is 7 and I is 8. The grid that undoes the key is 15, 20 above 17, 9. 7 × 15 + 8 × 17 = 241. 241 mod 26 = 7: H. 7 × 20 + 8 × 9 = 212. 212 mod 26 = 4: E."
        );
        let rails = find("rail-fence").unwrap();
        assert_eq!(rails.working(&[3], "Meet", false), None);
    }

    /// The moving picture is drawn from the lesson's code, the result from the owner's.
    #[test]
    fn the_pictures_agree_with_the_ciphers() {
        use crate::algorithms::transposition::{column_order, rail_order, rearrange};
        let text = "Namaste, दुनिया! 🙂 Meet me at the ghat";
        for len in 0..=30 {
            let part: Vec<char> = text.chars().take(len).collect();
            let message: String = part.iter().collect();
            for rails in 2..=10 {
                let moved: String = rearrange(&part, &rail_order(len, rails)).iter().collect();
                let secret = find("rail-fence")
                    .unwrap()
                    .run(&[rails as u8], &message, false);
                assert_eq!(moved, secret);
            }
            for keyword in ["ZEBRAS", "banana", "a"] {
                let moved: String = rearrange(&part, &column_order(len, keyword))
                    .iter()
                    .collect();
                let secret = find("columnar")
                    .unwrap()
                    .run(&word(keyword), &message, false);
                assert_eq!(moved, secret);
            }
        }
    }

    #[test]
    fn repeating_the_keyword_over_the_letters() {
        let vigenere = find("vigenere").unwrap();
        let stacks = |text, decrypt| vigenere.stacks(&word("LEMON"), text, decrypt);
        assert_eq!(
            stacks("At tack", false)[..3],
            ["ALL", "TEX", "TMF"].map(String::from)
        );
        assert_eq!(
            stacks("Lx fopv", true)[..3],
            ["ALL", "TEX", "TMF"].map(String::from)
        );
        let hill = find("hill").unwrap();
        assert_eq!(
            hill.stacks(&[3, 2, 3, 5], "Hel", false),
            ["HH", "EI", "LY", "XH"]
        );
        assert!(hill.stacks(&[2, 4, 6, 8], "Hel", false).is_empty());
    }
}
