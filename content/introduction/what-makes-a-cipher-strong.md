You could keep your method secret. So why do experts publish theirs?

## Assume the enemy knows the system

Methods leak. Machines are captured, software is taken apart, and people change sides. If your safety depends on nobody knowing the method, one leak ruins it for everyone, and inventing a new method is slow.

A key is different. It is short, each pair of people has their own, and it can be replaced in a moment. So Kerckhoffs argued in 1883 that a system should stay secure even if everything about it, except the key, becomes known.

This is **Kerckhoffs’s principle**. Relying on a secret method instead is called *security through obscurity*.

## First requirement: too many keys to try

The simplest attack is to try every key. This is a **brute-force attack**, and it works very well against a shift cipher.

{{demo:try-every-key}}

A shift cipher has only 25 useful keys. The number of possible keys is called the **key space**, and modern ciphers make it enormous.

| Cipher | Possible keys |
| --- | --- |
| Shift cipher | 25 that change anything |
| DES (1977) | 2⁵⁶, about 72 thousand million million |
| AES-128 | 2¹²⁸, about 340 million million million million million million |

DES keys can be searched with affordable hardware today. For AES-128, a machine testing a million million keys every second would need around ten million million million years to try them all.

## Second requirement: no shortcuts

A huge key space is necessary, but it is not enough.

A cipher that swaps each letter for any other has about 2⁸⁸ possible keys, far more than DES. Yet people solve these as newspaper puzzles, because [counting letters](/learn/introduction/history-before-computers) avoids the search completely.

So a strong cipher must leave no useful pattern in the ciphertext. For a good cipher, the best known attack is not meaningfully better than trying every key.

## How strong is the attacker?

Designers assume that attackers have more than a stolen ciphertext:

- **Ciphertext only:** they have just the scrambled messages.
- **Known plaintext:** they also have some matching pairs, perhaps because every message starts the same way.
- **Chosen plaintext:** they can get messages of their choice encrypted and study the results.

A modern cipher is expected to survive all of these, even when the attacker collects a great many messages.

## Why not invent your own?

Making a cipher that *you* cannot break is easy. That says very little, because attackers may know techniques that you do not. Trusted ciphers have been attacked by many experts for years.

Inventing ciphers to learn is an excellent exercise, and this site encourages it. To protect real data, use a well-reviewed library and a current standard. Even with a strong cipher, most failures come from how it is used: weak keys, leaked keys and faulty software.

## Check yourself

<details><summary>A company says its encryption is safe because the algorithm is a trade secret. Should that reassure you?</summary><p>No. It means outside experts have not been able to check it, and that security may fail if the secret leaks. A well-studied public algorithm is a better sign.</p></details>

<details><summary>Adding one bit to a key does what to a brute-force attack?</summary><p>It doubles the number of keys, so the search takes twice as long. Ten extra bits make it about a thousand times longer.</p></details>

<details><summary>Letter substitution has more keys than DES. Why is it weaker in practice?</summary><p>Its ciphertext keeps the letter patterns of the language, so an attacker can work out the key without searching for it.</p></details>

## Sources

- [Kerckhoffs, La cryptographie militaire (1883), with an English summary of the principles](https://www.petitcolas.net/kerckhoffs/index.html)
- [NIST FIPS 46: Data Encryption Standard (1977)](https://csrc.nist.gov/pubs/fips/46/final)
- [NIST FIPS 197: Advanced Encryption Standard](https://csrc.nist.gov/pubs/fips/197/final)
