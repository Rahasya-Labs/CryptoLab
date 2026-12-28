`TmFtYXN0ZQ==` looks secret. It is not. It says “Namaste”.

Anyone can turn it back into readable text, because it uses Base64, a public way of writing data. No key is involved. Mixing up *looks scrambled* and *is protected* is one of the most common mistakes in security.

## Four different jobs

| | Purpose | Needs a key? | Can it be reversed? |
| --- | --- | --- | --- |
| **Encoding** | Represent data in another form | No | Yes, by anyone |
| **Encryption** | Keep data secret | Yes | Yes, with the right key |
| **Hashing** | Make a short fingerprint of data | No | No |
| **Steganography** | Hide that a message exists | Not necessarily | Yes, if you know where to look |

The quickest test is to ask: *what stops a stranger from reading this?* For encryption, the answer is the key. For encoding, the answer is nothing.

{{demo:encoding}}

## Encoding: a shared way of writing

Computers store only numbers, so text needs an agreed numbering. **UTF-8** is the usual one today. In UTF-8, the letter N is one byte, while the Devanagari letter न takes three. What looks like one letter on screen may take even more, because vowel signs and joined consonants are stored as separate parts.

**Base64** writes any data using 64 common characters. It helps when a system can carry only plain text, such as attachments in email. It makes data about a third longer and protects nothing.

## Encryption: secret without the key

Encryption also changes how data looks, but going back requires a key. The shift cipher in the demo is encryption, just very weak: there are so few keys that anyone can [try them all](/learn/introduction/what-makes-a-cipher-strong).

## Hashing: a fingerprint

A **hash function** turns data of any size into a short value of fixed size. The same input always gives the same value, and a tiny change gives a completely different one. With SHA-256:

- `Namaste` gives `f33c966127b78502`…
- `namaste` gives `8e9177ca98ef097a`…

A whole film and a single word both become 32 bytes. A good hash function is designed so that nobody knows a practical way to work back from the result to an input, and there is no key that undoes it.

That does not make a hash a safe hiding place, though. If the input is easy to guess, an attacker can hash many guesses and compare. This is why passwords need special, deliberately slow hash functions.

## Steganography: hiding that there is a message

Invisible ink hides a message on paper. Tiny changes to the colours of a photo can hide one in a file. The weakness is that once someone looks in the right place, hiding alone gives no protection. Encrypting first and hiding second gives both.

## Check yourself

<details><summary>An app stores passwords in Base64 “for security”. What is wrong?</summary><p>Base64 has no key, so anyone who gets the data can read every password at once. Passwords should be stored using a slow password-hashing function.</p></details>

<details><summary>A download page lists a SHA-256 value beside the file. What can you check with it?</summary><p>That your copy matches the file the value was made from. If an attacker could change the page as well, they could change both, so you also need to trust where the value came from.</p></details>

<details><summary>Can you decrypt a hash?</summary><p>No. Hashing uses no key, and no practical way is known to reverse a good hash function. You can only guess an input, hash it and compare.</p></details>

## Sources

- [RFC 4648: Base64 and related encodings](https://datatracker.ietf.org/doc/html/rfc4648)
- [RFC 3629: UTF-8](https://datatracker.ietf.org/doc/html/rfc3629)
- [NIST FIPS 180-4: Secure Hash Standard, including SHA-256](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)
