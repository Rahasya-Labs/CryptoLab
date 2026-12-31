Eve has a message written with the [affine cipher](/algorithms/affine), and no key. She guesses what just two letters stand for. Is that enough?

## Two guesses

Some letters are far more common than others. In English, E and T are usually near the top. So Eve [counts the letters](/learn/by-hand/breaking-by-counting) in the secret message, and guesses that the commonest ones stand for E and T.

Each guess is one equation. Say she guesses that E, number 4, is written as C, number 2. Then (a × 4 + b) mod 26 = 2.

The picture shows all 312 keys: one row for each a, one column for each b. Step through it to see which keys still fit after each guess.

{{demo:two-letters}}

## Solving instead of searching

Eve does not need the picture. Say T, number 19, is written as Z, number 25. She has two equations, both mod 26:

1. a × 4 + b = 2
2. a × 19 + b = 25

Take the second from the first, and b disappears: a × (4 − 19) = 2 − 25, so a × (−15) = −23. Add 26 to both numbers to bring them above 0:

3. a × 11 = 3

Multiply both sides by the [inverse](/maths/modular-inverse) of 11, which is 19: a = 3 × 19 = 57, and 57 mod 26 = **5**.

Put a = 5 into the first equation: 5 × 4 + b = 2, so b = 2 − 20 = −18, and −18 mod 26 = **8**.

The key is a = 5, b = 8.

## When two letters are not enough

What matters is how far apart the two plain letters are.

| Distance apart | Keys that fit two correct guesses |
| --- | --- |
| Odd, but not 13 | One. The distance has an inverse. |
| Even | One. The equation has two answers for a, but one of them is even, so it cannot be a key. |
| Exactly 13, such as A and N | Twelve. The second guess tells Eve nothing new. |

If a guess is wrong, often no key fits at all. That is useful too: Eve knows to guess again. If a wrong guess does give a key, the message decrypts to nonsense.

## Check yourself

<details><summary>Why does one guess leave 12 keys?</summary><p>For each of the 12 values of a, exactly one b makes the guess true.</p></details>
<details><summary>Eve correctly guesses A and N. How many keys fit?</summary><p>Twelve. They are 13 apart, so she needs one more letter.</p></details>
<details><summary>Would a bigger alphabet make the affine cipher safe?</summary><p>No. There would be more keys to try, but the key would still be only two numbers, and a few guessed letters would give them away.</p></details>

## Sources

- [Wikipedia: Affine cipher, weaknesses](https://en.wikipedia.org/wiki/Affine_cipher)
