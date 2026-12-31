The affine cipher accepts 5 as its key **a**, but not 4 or 13. What do the bad numbers have in common with 26?

## The largest number that divides both

A **divisor** of a number divides it with nothing left over. The **greatest common divisor** of two numbers is the largest divisor they share. For 26 and 4 it is 2. For 26 and 13 it is 13.

When the greatest common divisor is 1, the two numbers are called **coprime**. The key **a** must be coprime with 26.

## Euclid's algorithm, drawn

There is a quick way to find it that needs no list of divisors. Draw a rectangle 26 wide and **a** tall. Cut off the biggest square that fits. Do the same with what is left, until nothing is left. The side of the last square is the greatest common divisor.

{{demo:squares}}

In numbers, each round divides the larger side by the smaller and keeps only the remainder. This is **Euclid's algorithm**. It is named after the Greek mathematician Euclid, who described it in his *Elements*, around 300 BC.

## Which keys work

Only 12 numbers below 26 are coprime with it: 1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23 and 25. The other key, **b**, can be any of 26 numbers. So the affine cipher has 12 × 26 = 312 keys, few enough for a computer to try them all at once.

## Check yourself

<details><summary>What is the greatest common divisor of 26 and 8?</summary><p>2.</p></details>
<details><summary>Can a be 9?</summary><p>Yes. 9 and 26 share no divisor except 1.</p></details>
<details><summary>Why can a never be even?</summary><p>26 is even, so an even a shares the divisor 2 with it.</p></details>

## Sources

- [Wikipedia: Euclidean algorithm](https://en.wikipedia.org/wiki/Euclidean_algorithm)
- [Wikipedia: Affine cipher](https://en.wikipedia.org/wiki/Affine_cipher)
