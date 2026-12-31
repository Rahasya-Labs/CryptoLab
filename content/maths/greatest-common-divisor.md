The [affine cipher](/algorithms/affine) accepts 5 as its key a, but not 4 or 13. What is wrong with those two?

## The largest number that divides both

A **divisor** of a number divides it with nothing left over. The divisors of 26 are 1, 2, 13 and 26. The **greatest common divisor** of two numbers is the largest divisor they share. It is often written gcd.

| a | Divisors shared with 26 | gcd | Can a be a key? |
| --- | --- | --- | --- |
| 4 | 1, 2 | 2 | No |
| 5 | 1 | 1 | Yes |
| 13 | 1, 13 | 13 | No |

Two numbers whose greatest common divisor is 1 are called **coprime**. They need not be prime themselves: 9 and 26 are coprime.

## Why a shared divisor spoils the key

Take a = 4, which shares the divisor 2 with 26. A is 0, and 4 × 0 = 0. N is 13, and 4 × 13 = 52, which is also 0 mod 26. So A and N would be written the same way, and the receiver could not tell which one was meant.

When a and 26 are coprime this never happens: 26 different letters always become 26 different letters.

## Euclid's algorithm, drawn

You can find the greatest common divisor without listing any divisors. Draw a rectangle 26 wide and a tall. Cut off the biggest square that fits. Do the same with what is left, until nothing is left. The side of the last square is the answer.

{{demo:squares}}

It works because a number that divides both sides also divides what is left after each cut. So the greatest common divisor never changes while the rectangle shrinks.

## The same thing in numbers

Cutting equal squares one by one is slow. A division cuts them all at once. For 26 and 11:

| Division | Squares cut | Remainder |
| --- | --- | --- |
| 26 = 2 × 11 + 4 | two of 11 by 11 | 4 |
| 11 = 2 × 4 + 3 | two of 4 by 4 | 3 |
| 4 = 1 × 3 + 1 | one of 3 by 3 | 1 |
| 3 = 3 × 1 + 0 | three of 1 by 1 | 0 |

The last remainder before 0 is the greatest common divisor: here, 1. This is **Euclid's algorithm**, named after the Greek mathematician who set it down in his *Elements* around 300 BC. It stays fast even for numbers hundreds of digits long.

## Counting the keys

26 is 2 × 13, so a must be odd and must not be 13. That leaves 12 numbers: 1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23 and 25.

The other key, b, can be any of 26 numbers, because adding can always be undone. So the affine cipher has 12 × 26 = 312 keys. One of them, a = 1 with b = 0, changes nothing. A computer can try them all in an instant.

## Check yourself

<details><summary>What is the greatest common divisor of 26 and 8?</summary><p>2. 26 = 3 × 8 + 2, then 8 = 4 × 2 + 0. The last remainder before 0 is 2.</p></details>
<details><summary>Can a be 9?</summary><p>Yes. 9 and 26 share no divisor except 1.</p></details>
<details><summary>Why can a never be even?</summary><p>26 is even, so an even a shares the divisor 2 with it. Then pairs of letters 13 places apart are written the same way.</p></details>

## Sources

- [Handbook of Applied Cryptography, chapter 2: Euclidean algorithm, 2.104](https://cacr.uwaterloo.ca/hac/about/chap2.pdf)
- [Wikipedia: Euclidean algorithm](https://en.wikipedia.org/wiki/Euclidean_algorithm)
- [Wikipedia: Affine cipher](https://en.wikipedia.org/wiki/Affine_cipher)
