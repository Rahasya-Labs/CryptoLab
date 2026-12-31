Encrypting multiplies by 5. Decrypting has to undo that, but there are no fractions on a clock. Which whole number does the job?

## The number that undoes

The **modular inverse** of **a** is a number that, multiplied by **a**, leaves 1 mod 26. The inverse of 5 is 21, because 5 × 21 = 105, and 105 is one more than four turns of 26. So multiplying by 21 undoes multiplying by 5.

An inverse exists only when **a** and 26 are [coprime](/algorithms/maths/greatest-common-divisor).

## The extended Euclidean algorithm

Trying every number works for 26, but not for the huge numbers in modern cryptography. The **extended Euclidean algorithm** runs Euclid's divisions and keeps one extra number, **t**, on each row. On every row, **t** × **a** and the remainder are equal mod 26. So when the remainder is 1, **t** is the inverse.

{{demo:ladder}}

## An old Indian method

The mathematician **Āryabhaṭa** (476–550 CE) described, very briefly, a method for solving equations in whole numbers, in his *Āryabhaṭīya*. Later writers called it **kuṭṭaka**, the "pulveriser", because it breaks large numbers into smaller ones. It can be seen as a forerunner of the extended Euclidean algorithm. It was used for problems such as calculations in astronomy, not for secret writing.

## Check yourself

<details><summary>What is the inverse of 3 mod 26?</summary><p>9, because 3 × 9 = 27, which is 1 mod 26.</p></details>
<details><summary>Does 4 have an inverse mod 26?</summary><p>No. 4 and 26 share the divisor 2.</p></details>
<details><summary>What is the inverse of 25?</summary><p>25 itself: 25 × 25 = 625, which is 1 mod 26.</p></details>

## Sources

- [Wikipedia: Modular multiplicative inverse](https://en.wikipedia.org/wiki/Modular_multiplicative_inverse)
- [Wikipedia: Extended Euclidean algorithm](https://en.wikipedia.org/wiki/Extended_Euclidean_algorithm)
- [Wikipedia: Kuṭṭaka](https://en.wikipedia.org/wiki/Ku%E1%B9%AD%E1%B9%ADaka)
