pub fn shift(text: &str, key: u8) -> String {
    let shift = key % 26;
    let rotate = |c: char, first: u8| char::from(first + (c as u8 - first + shift) % 26);
    text.chars()
        .map(|c| match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        })
        .collect()
}

pub fn reverse(text: &str) -> String {
    let rotate = |c: char, first: u8| char::from(first + (25 + first - c as u8) % 26);
    text.chars()
        .map(|c| match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        })
        .collect()
}

pub fn affine(text: &str, a: u8, b: u8, m: u8) -> String {
    let rotate = |c: char, first: u8| {
        let x = (c as u8 - first) as u32;
        let y = (a as u32 * x + b as u32) % m as u32;
        char::from(first + y as u8)
    };

    text.chars()
        .map(|c| match c {
            'a'..='z' => rotate(c, b'a'),
            'A'..='Z' => rotate(c, b'A'),
            _ => c,
        })
        .collect()
}

// Shifts each letter by the next letter of the key. Other characters do not use up the key.
pub fn vigenere(text: &str, key: &str, decrypt: bool) -> String {
    let shifts: Vec<u8> = key
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|k| k.to_ascii_lowercase() as u8 - b'a')
        .collect();
    assert!(!shifts.is_empty(), "key must contain at least one letter");

    let mut shifts = shifts.into_iter().cycle();
    text.chars()
        .map(|c| {
            if !c.is_ascii_alphabetic() {
                return c.to_string();
            }
            let k = shifts.next().unwrap();
            shift(&c.to_string(), if decrypt { 26 - k } else { k })
        })
        .collect()
}

// Function to Calculate the modular multiplicative inverse of a function (https://en.wikipedia.org/wiki/Modular_multiplicative_inverse)
pub fn modular_multiplicative_inverse(a: u8, m: u8) -> Option<u8> {
    let m = m as i32;
    let (mut t, mut new_t) = (0i32, 1i32);
    let (mut r, mut new_r) = (m, (a as i32).rem_euclid(m));

    while new_r != 0 {
        let q = r / new_r;
        (t, new_t) = (new_t, t - q * new_t);
        (r, new_r) = (new_r, r - q * new_r);
    }

    if r > 1 {
        None
    } else {
        Some(t.rem_euclid(m) as u8)
    }
}
