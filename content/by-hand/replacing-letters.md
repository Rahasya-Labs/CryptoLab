A shift cipher has only 25 useful keys, because the alphabet stays in order. What if any letter could stand for any other?

## The alphabet backwards

Start with a very old idea. Write A as Z, B as Y, C as X, and so on. This is **Atbash**, an old cipher from the Hebrew alphabet. Doing it twice brings the message back.

Atbash has no key. Once someone knows the trick, every message is open. [Muladeviya](/learn/introduction/secret-writing-in-india), from India, works in the same way with pairs of Sanskrit letters, and has the same weakness. The commentary that describes it also names a second method, *Kautiliya*, which swaps whole groups of sounds. Its verse is very short and modern descriptions of it differ, so we do not show a table here.

## A mixed alphabet

A key makes the difference. Choose a keyword, leave out repeated letters, and write the rest of the alphabet after it. That gives a new alphabet to put under the old one.

{{demo:substitution}}

This is **simple substitution**. The shift cipher is one small case of it, where the lower row is only slid along. The Roman writer Suetonius says that Julius Caesar wrote D for A, and so on through the alphabet.

How many mixed alphabets are there? A can become any of 26 letters, B any of the 25 that are left, and so on. In total:

403,291,461,126,605,635,584,000,000

That is about 2⁸⁸. Eve could never try them all by hand. A computer testing a million million alphabets every second would need more than ten million years.

It sounds safe. The next lesson shows why it is not.

## Letters as numbers

You do not have to replace letters with letters. The Greek historian **Polybius** describes a way to send any message across a distance at night. The alphabet is written on five tablets, with up to five letters on each. Torches raised on the left say which tablet. Torches on the right say which letter.

He credits the idea to Cleoxenus and Democlitus, and says that he improved it himself. Here it is with the English alphabet, where I and J share a square.

{{demo:polybius}}

Is this a cipher? Not as Polybius describes it. The order of the letters is no secret, so anyone who knows the system can read the torches. It is an [encoding](/learn/introduction/encoding-encryption-hashing): a way to carry a message, not to hide it.

If you mix the letters in the square with a keyword, it becomes a cipher. But then it is simple substitution again, with pairs of numbers in place of letters.

## How it fails

Look at your ciphertext above. If your message has two E’s, the same letter appears for both. Each letter always wears **the same disguise**. That is the crack, and in the next lesson you will open it.

**Status: broken**, even with 2⁸⁸ keys.

## Check yourself

<details><summary>What does NAMASTE become in Atbash?</summary><p>MZNZHGV. Do the same again and NAMASTE comes back.</p></details>

<details><summary>Why is Polybius’s system an encoding and not a cipher?</summary><p>It has no secret. Anyone who knows how the letters are arranged can read the signals.</p></details>

<details><summary>The keyword is MANGO. Which letters do A, B, C, D, E and F become?</summary><p>M, A, N, G, O and B. After the keyword comes the rest of the alphabet, and B is the first letter not used yet.</p></details>

## Sources

- [Suetonius: Life of Julius Caesar, chapter 56](https://www.gutenberg.org/ebooks/6400)
- [Polybius: The Histories, book 10, chapters 45 to 47, translated by Evelyn Shuckburgh](https://www.gutenberg.org/ebooks/44126)
- [Introduction to the Avantisundarikathasara, with the verses for Kautiliya and Muladeviya](https://ambuda.org/proofing/avntisundriikthaasaarh/13/revision/26509)
- [Wikipedia: Atbash](https://en.wikipedia.org/wiki/Atbash) and [Substitution cipher, the source of the examples we test our code with](https://en.wikipedia.org/wiki/Substitution_cipher)
