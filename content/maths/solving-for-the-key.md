Eve has an [affine](/algorithms/affine) message and no key. She guesses what just two letters stand for. Is that enough?

## Two guesses

Some letters are far more common than others. In English, E and T come near the top. So Eve guesses that the commonest letters in the secret message stand for them.

Each guess is one equation. If E, number 4, is written as C, number 2, then 2 = **a** × 4 + **b**, mod 26. The picture shows every one of the 312 keys. Watch how many are left after each guess.

{{demo:two-letters}}

## Solving instead of searching

Subtract one equation from the other and **b** disappears. For E written as C and T written as Z, what is left is 3 = **a** × 11. Multiply by the [inverse](/maths/modular-inverse) of 11, which is 19, and **a** = 5. Then **b** = 8.

If the difference between the two plain letters has no inverse, more than one key fits. Eve then needs a third letter, or tries the few that are left.

## Check yourself

<details><summary>Why does one guess leave 12 keys?</summary><p>For each of the 12 values of a, exactly one b makes the guess true.</p></details>
<details><summary>Why are two letters enough here?</summary><p>There are two unknown numbers, and the difference of the plain letters has an inverse.</p></details>
<details><summary>What does this say about the affine cipher?</summary><p>It is broken. A little guessing gives away the whole key.</p></details>

## Sources

- [Wikipedia: Affine cipher](https://en.wikipedia.org/wiki/Affine_cipher)
