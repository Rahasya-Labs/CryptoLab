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
