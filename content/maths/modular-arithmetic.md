It is 9 o'clock. What time will it be in 4 hours? Not 13 o'clock on a clock face: 1 o'clock. Ciphers count the same way.

## Counting round a circle

**Modular arithmetic** is counting that starts again after a fixed number. That number is the **modulus**. A clock face has modulus 12. The English alphabet has 26 letters, so ciphers that move letters use modulus 26.

Give each letter a number: A is 0, B is 1, and so on to Z, which is 25. After 25 comes 0 again. To find where a large number lands, take away whole turns of 26 and keep what is left. That is written **mod 26**. For example, 30 mod 26 is 4, the letter E.

## Jumping round the alphabet

The [affine cipher](/algorithms/affine) multiplies a letter's number by a key called **a**. Start at A and jump **a** places at a time. Which letters do you reach?

{{demo:clock}}

Try 5, then 13. With 5 you reach every letter. With 13 you only ever reach A and N, so many different letters would be written the same way, and nobody could tell them apart again. The [next page](/maths/greatest-common-divisor) shows how to know which numbers work.

## Check yourself

<details><summary>What is 40 mod 26?</summary><p>14. Take away one turn of 26.</p></details>
<details><summary>Which letter is 3 places after Y?</summary><p>B. Y is 24, and 24 + 3 = 27, which is 1 mod 26.</p></details>
<details><summary>Which letters do you reach jumping 2 at a time from A?</summary><p>Only the 13 letters with even numbers: A, C, E and so on.</p></details>

## Sources

- [Wikipedia: Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic)
