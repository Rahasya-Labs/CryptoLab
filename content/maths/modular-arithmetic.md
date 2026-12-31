It is 9 o'clock. What will a 12-hour clock show in 4 hours? Not 13, but 1. Ciphers count the same way.

## Counting round a circle

**Modular arithmetic** is counting that starts again after a fixed number. That number is the **modulus**. A clock face has modulus 12. The English alphabet has 26 letters, so its ciphers use modulus 26.

Give each letter a number, starting from 0: A is 0, B is 1, and so on to Z, which is 25. After 25 comes 0 again.

**mod 26** means: add or take away whole turns of 26 until the number is between 0 and 25.

| Sum | Turns of 26 | Result | Letter |
| --- | --- | --- | --- |
| 24 + 3 = 27 | take away 1 | 27 mod 26 = 1 | B |
| 5 × 12 + 8 = 68 | take away 2 | 68 mod 26 = 16 | Q |
| 2 − 5 = −3 | add 1 | −3 mod 26 = 23 | X |

The last row matters for decrypting, which often goes below 0. Counting back 3 from A gives X.

## Three ciphers, one kind of sum

Call the number of the plain letter x. Each cipher works out the number of the secret letter:

| Cipher | Sum |
| --- | --- |
| [Caesar](/algorithms/caesar) | (x + key) mod 26 |
| [Atbash](/algorithms/atbash) | 25 − x |
| [Affine](/algorithms/affine) | (a × x + b) mod 26 |

## Multiplying is jumping

Adding slides the whole alphabet along. Multiplying is different. To work out a × x, start at A and jump a places, x times. Where you land is what letter number x becomes.

{{demo:clock}}

With a = 5, the 26 jumps land on 26 different letters. Every letter gets a partner of its own, so the message can be turned back.

With a = 13, you only ever land on A and N. Half of the alphabet would be written as A and the other half as N, and nobody could tell them apart again. Adding b afterwards does not help: it only slides the result along.

[Greatest common divisor](/maths/greatest-common-divisor) shows how to tell the good numbers from the bad ones.

## Check yourself

<details><summary>What is 40 mod 26?</summary><p>14. Take away one turn of 26.</p></details>
<details><summary>What is −1 mod 26?</summary><p>25. Add one turn of 26. One place back from A is Z.</p></details>
<details><summary>Which letters do you reach jumping 2 at a time from A?</summary><p>Only the 13 letters with even numbers: A, C, E and so on. So a = 2 cannot be used as a key.</p></details>

## Sources

- [Handbook of Applied Cryptography, chapter 2, section 2.4.3: the integers modulo n](https://cacr.uwaterloo.ca/hac/about/chap2.pdf)
- [Wikipedia: Modular arithmetic](https://en.wikipedia.org/wiki/Modular_arithmetic)
