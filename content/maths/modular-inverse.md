Encrypting multiplies by 5. Decrypting has to undo that. But dividing by 5 often gives a fraction, and there is no letter number 3.2. What can we do instead?

## The number that undoes

Multiply by another whole number instead. The **modular inverse** of a is the number that gives 1 mod 26 when multiplied by a.

The inverse of 5 is 21, because 5 × 21 = 105, and 105 = 4 × 26 + 1. So multiplying by 5 and then by 21 is the same as multiplying by 1. It changes nothing.

An inverse exists when a and 26 are [coprime](/maths/greatest-common-divisor), and only then. These are all the pairs for 26. Each number undoes the other, and 1 and 25 undo themselves:

| a | 1 | 3 | 5 | 7 | 11 | 17 | 25 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Inverse** | 1 | 9 | 21 | 15 | 19 | 23 | 25 |

## Decrypting with it

The [affine cipher](/algorithms/affine) encrypts with (a × x + b) mod 26. To go back, undo the last step first: take away b, then multiply by the inverse of a.

With a = 5 and b = 8, M is written as Q. To read Q, which is number 16:

1. Take away b: 16 − 8 = 8.
2. Multiply by the inverse of 5: 21 × 8 = 168.
3. Take away whole turns: 168 mod 26 = 12, which is M.

## The extended Euclidean algorithm

For 26 you could try every number until one works. Modern ciphers such as RSA use numbers hundreds of digits long, so they need a quicker way.

The **extended Euclidean algorithm** does the same divisions as [Euclid's algorithm](/maths/greatest-common-divisor), and keeps one more number, t, on each row. The first two rows are always 26 with t = 0, and a with t = 1. For each new row:

- divide the remainder two rows up by the remainder one row up, and count how many times it fits
- new remainder = remainder two rows up − times × remainder one row up
- new t = t two rows up − times × t one row up

On every row, t × a equals the remainder, mod 26. So on the row where the remainder is 1, t is the inverse. If t is below 0, add 26.

{{demo:ladder}}

## An old Indian method

**Āryabhaṭa**, born in 476 CE, gave a method for solving equations in whole numbers in his *Āryabhaṭīya*, a work on astronomy. It became known as **kuṭṭaka**, from a word meaning “to pulverise”, because it breaks a problem into smaller and smaller ones. His verses are very short, and **Bhāskara I** explained the method in detail later.

The kuṭṭaka uses the same repeated division, and solves the same kind of equation, as the extended Euclidean algorithm. The problem came from working out the movements of the planets.

## Check yourself

<details><summary>What is the inverse of 3 mod 26?</summary><p>9, because 3 × 9 = 27, which is 1 mod 26.</p></details>
<details><summary>Does 4 have an inverse mod 26?</summary><p>No. 4 times anything is even, and taking away 26s keeps it even. It can never be 1.</p></details>
<details><summary>The row with remainder 1 has t = −7. What is the inverse?</summary><p>19, because −7 + 26 = 19.</p></details>

## Sources

- [Handbook of Applied Cryptography, chapter 2: inverses, 2.117 and 2.142, and the extended Euclidean algorithm, 2.107](https://cacr.uwaterloo.ca/hac/about/chap2.pdf)
- [MacTutor History of Mathematics, University of St Andrews: Aryabhata the Elder](https://mathshistory.st-andrews.ac.uk/Biographies/Aryabhata_I/)
- [Wikipedia: Kuṭṭaka](https://en.wikipedia.org/wiki/Ku%E1%B9%AD%E1%B9%ADaka)
