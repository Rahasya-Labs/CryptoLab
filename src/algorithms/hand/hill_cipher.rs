//! Hill Cipher is a polygraphic substitution cipher. This cipher uses matrix multiplication.
//! link : <https://en.wikipedia.org/wiki/Hill_cipher>
//!
//! # Required:
//! - `message`: actual message that needs to be encrypted
//! - `x`: a row vector of `n` letters from the message, each letter mapped to 0..=25
//! - `key`: a matrix of size n x n, whose determinant has no common factor with 26
//!
//! # Encryption
//! ```text
//! encrypted = x @ key mod 26
//! ```
//!
//! # Decryption
//! ```text
//! decrypted = encrypted @ key_inv mod 26
//! key_inv   = det^{-1} * adjugate(key) mod 26
//! ```
//!
//! Only English letters are changed. Other characters stay where they are.
//! If the letters do not fill the last block, `X` is added at the end.

use super::{base::Cipher, utils::modular_multiplicative_inverse};

type Matrix = Vec<Vec<u8>>;

pub struct HillCipher {
    pub key: Matrix,
}

// The matrix without one row and one column
fn minor(matrix: &[Vec<u8>], row: usize, column: usize) -> Matrix {
    let mut minor = matrix.to_vec();
    minor.remove(row);
    for r in &mut minor {
        r.remove(column);
    }
    minor
}

// Determinant mod 26, expanded along the first row. Fine for small keys.
fn determinant(matrix: &[Vec<u8>]) -> u8 {
    if matrix.is_empty() {
        return 1;
    }
    let sum = (0..matrix.len()).fold(0i64, |sum, column| {
        let sign = if column % 2 == 0 { 1 } else { -1 };
        let term = matrix[0][column] as i64 * determinant(&minor(matrix, 0, column)) as i64;
        (sum + sign * term).rem_euclid(26)
    });
    sum as u8
}

impl HillCipher {
    fn get_inverse(&self) -> Matrix {
        let n = self.key.len();
        assert!(
            n > 0 && self.key.iter().all(|row| row.len() == n),
            "key must be a square matrix"
        );
        let det_inv = modular_multiplicative_inverse(determinant(&self.key), 26)
            .expect("key determinant and 26 must be coprime");

        (0..n)
            .map(|row| {
                (0..n)
                    .map(|column| {
                        // The adjugate is the transpose of the cofactors
                        let sign = if (row + column) % 2 == 0 { 1 } else { -1 };
                        let cofactor = sign * determinant(&minor(&self.key, column, row)) as i64;
                        (det_inv as i64 * cofactor).rem_euclid(26) as u8
                    })
                    .collect()
            })
            .collect()
    }
}

// Multiplies each block of letters by the matrix and puts the results back in place
fn transform(message: &str, matrix: &[Vec<u8>]) -> String {
    let n = matrix.len();
    let mut numbers: Vec<u32> = message
        .chars()
        .filter(char::is_ascii_alphabetic)
        .map(|c| (c.to_ascii_uppercase() as u8 - b'A') as u32)
        .collect();
    numbers.resize(numbers.len().next_multiple_of(n), (b'X' - b'A') as u32);

    let mut output = numbers.chunks(n).flat_map(|x| {
        (0..n).map(move |column| {
            let sum: u32 = (0..n).map(|i| x[i] * matrix[i][column] as u32 % 26).sum();
            b'A' + (sum % 26) as u8
        })
    });

    let mut result: String = message
        .chars()
        .map(|c| {
            if !c.is_ascii_alphabetic() {
                return c;
            }
            let letter = char::from(output.next().unwrap());
            if c.is_ascii_lowercase() {
                letter.to_ascii_lowercase()
            } else {
                letter
            }
        })
        .collect();
    result.extend(output.map(char::from));
    result
}

impl Cipher for HillCipher {
    fn encrypt(&self, message: &str) -> String {
        // Refuse a key that could not decrypt the result
        self.get_inverse();
        transform(message, &self.key)
    }

    fn decrypt(&self, message: &str) -> String {
        let inverse = self.get_inverse();
        let letters = message.chars().filter(char::is_ascii_alphabetic).count();
        assert!(
            letters % inverse.len() == 0,
            "encrypted message must contain whole blocks"
        );
        transform(message, &inverse)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The Wikipedia example (key GYBNQKURP), transposed because we use row vectors
    fn example() -> HillCipher {
        HillCipher {
            key: vec![vec![6, 13, 20], vec![24, 16, 17], vec![1, 10, 15]],
        }
    }

    #[test]
    fn known_examples() {
        assert_eq!(example().encrypt("ACT"), "POH");
        assert_eq!(example().encrypt("CAT"), "FIN");
        assert_eq!(example().decrypt("POH"), "ACT");
    }

    #[test]
    fn known_inverse() {
        let expected = vec![vec![8, 21, 21], vec![5, 8, 12], vec![10, 21, 8]];
        assert_eq!(example().get_inverse(), expected);
    }

    #[test]
    fn keeps_case_and_punctuation_and_pads() {
        let encrypted = example().encrypt("Namastey!!!");
        assert_eq!(encrypted.len(), "Namastey!!!".len() + 1);
        assert_eq!(example().decrypt(&encrypted), "Namastey!!!X");
    }

    #[test]
    fn two_by_two_key() {
        let cipher = HillCipher {
            key: vec![vec![3, 3], vec![2, 5]],
        };
        assert_eq!(cipher.decrypt(&cipher.encrypt("Namastey")), "Namastey");
    }

    #[test]
    #[should_panic(expected = "coprime")]
    fn rejects_a_key_without_an_inverse() {
        let cipher = HillCipher {
            key: vec![vec![2, 4], vec![6, 8]],
        };
        cipher.encrypt("hi");
    }
}
