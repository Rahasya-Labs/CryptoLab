//! The arithmetic behind the ciphers, small enough to draw. For teaching.

/// The greatest common divisor, by Euclid's algorithm.
pub fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

#[derive(Clone, Copy)]
pub struct Square {
    pub x: u32,
    pub y: u32,
    pub side: u32,
}

/// Cuts the biggest square from a rectangle, again and again, until nothing is left.
pub fn squares(mut width: u32, mut height: u32) -> Vec<Square> {
    let (mut x, mut y) = (0, 0);
    let mut cut = Vec::new();
    while width > 0 && height > 0 {
        let side = width.min(height);
        cut.push(Square { x, y, side });
        if width >= height {
            x += side;
            width -= side;
        } else {
            y += side;
            height -= side;
        }
    }
    cut
}

/// The places visited by jumping `a` at a time round a circle of `m`, until back at 0.
pub fn jumps(a: u32, m: u32) -> Vec<u32> {
    (0..=m / gcd(m, a)).map(|step| step * a % m).collect()
}

/// One row of the extended Euclidean algorithm. `t * a` leaves `remainder` on a clock of `m`.
#[derive(Clone, Copy)]
pub struct Row {
    /// How many times the row above fits into the one above that.
    pub times: Option<i32>,
    pub remainder: i32,
    pub t: i32,
}

/// Every row, down to the one whose remainder is 0.
pub fn ladder(a: u32, m: u32) -> Vec<Row> {
    let row = |remainder, t| Row {
        times: None,
        remainder,
        t,
    };
    let mut rows = vec![row(m as i32, 0), row(a as i32, 1)];
    loop {
        let [above, last] = [rows[rows.len() - 2], rows[rows.len() - 1]];
        if last.remainder == 0 {
            return rows;
        }
        let times = above.remainder / last.remainder;
        rows.push(Row {
            times: Some(times),
            remainder: above.remainder - times * last.remainder,
            t: above.t - times * last.t,
        });
    }
}

/// The number that undoes multiplying by `a` on a clock of `m`, if there is one.
pub fn inverse(a: u32, m: u32) -> Option<u32> {
    let rows = ladder(a, m);
    let divisor = rows[rows.len() - 2];
    (divisor.remainder == 1).then(|| divisor.t.rem_euclid(m as i32) as u32)
}

/// A number as mathematics writes it, with a true minus sign.
pub fn signed(number: i32) -> String {
    number.to_string().replace('-', "−")
}

/// Every affine key `(a, b)` for the 26 English letters.
pub fn keys() -> impl Iterator<Item = (u32, u32)> {
    (1..26)
        .filter(|&a| gcd(26, a) == 1)
        .flat_map(|a| (0..26).map(move |b| (a, b)))
}

/// Whether the key writes letter number `plain` as letter number `cipher`.
pub fn fits((a, b): (u32, u32), plain: u32, cipher: u32) -> bool {
    (a * plain + b) % 26 == cipher
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::algorithms::hand::{affine_cipher::AffineCipher, base::Cipher, utils};

    /// https://en.wikipedia.org/wiki/Euclidean_algorithm
    #[test]
    fn greatest_common_divisor() {
        assert_eq!(gcd(1071, 462), 21);
        assert_eq!(gcd(26, 13), 13);
        assert_eq!(gcd(26, 5), 1);
        assert_eq!(gcd(7, 0), 7);
    }

    #[test]
    fn squares_fill_the_rectangle_and_end_at_the_divisor() {
        for height in 1..=25 {
            let cut = squares(26, height);
            let area: u32 = cut.iter().map(|s| s.side * s.side).sum();
            assert_eq!(area, 26 * height);
            assert_eq!(cut.last().unwrap().side, gcd(26, height));
        }
        assert_eq!(squares(26, 11).len(), 8);
    }

    #[test]
    fn jumps_come_home_after_reaching_their_letters() {
        assert_eq!(jumps(13, 26), [0, 13, 0]);
        assert_eq!(jumps(5, 26).len(), 27);
        assert_eq!(jumps(5, 26)[21], 1);
    }

    #[test]
    fn ladder_finds_the_same_inverse_as_the_cipher() {
        let rows: Vec<_> = ladder(11, 26).iter().map(|r| (r.remainder, r.t)).collect();
        assert_eq!(rows, [(26, 0), (11, 1), (4, -2), (3, 5), (1, -7), (0, 26)]);
        for a in 1..26 {
            assert_eq!(
                inverse(a, 26),
                utils::modular_multiplicative_inverse(a as u8, 26).map(u32::from),
                "a={a}"
            );
        }
    }

    #[test]
    fn keys_that_fit_agree_with_the_cipher() {
        assert_eq!(keys().count(), 312);
        let fitting: Vec<_> = keys()
            .filter(|&key| fits(key, 4, 2) && fits(key, 19, 25))
            .collect();
        assert_eq!(fitting, [(5, 8)]);
        let cipher = AffineCipher { a: 5, b: 8, m: 26 };
        assert_eq!(cipher.encrypt("ET"), "CZ");
    }

    /// The table on the page about solving for the key.
    #[test]
    fn two_correct_letters_leave_one_key_unless_they_are_13_apart() {
        for (a, b) in keys() {
            for (first, second) in (0..26).flat_map(|p| (0..26).map(move |q| (p, q))) {
                if first == second {
                    continue;
                }
                let write = |plain| (a * plain + b) % 26;
                let left = keys()
                    .filter(|&key| {
                        fits(key, first, write(first)) && fits(key, second, write(second))
                    })
                    .count();
                let apart = first.abs_diff(second);
                assert_eq!(left, if apart == 13 { 12 } else { 1 }, "{first} {second}");
            }
        }
    }
}
