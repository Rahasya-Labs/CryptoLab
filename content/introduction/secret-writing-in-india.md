How would you warn someone about a trap while the people who set it are listening?

India has old answers to that question. Some are stories, some are rules for spies, and one is a cipher that you can still use today.

## A warning in the Mahabharata

Duryodhana plans to send the Pandavas to a house built to burn. Vidura knows, but he cannot say so in front of everyone. So he speaks to Yudhishthira in words that, in one English translation, are “unintelligible to all except Yudhishthira”.

His hints are riddles as well. He speaks of a weapon not made of steel, and of a jackal’s den with many ways out. Yudhishthira replies, “I have understood thee.” Afterwards, their mother Kunti has to ask what was said.

This is an epic, not a record of events. But it shows that its authors knew the idea: a message can be heard by all and understood by one.

## Spies in the Arthashastra

The **Arthashastra** is a treatise on running a state. Scholars debate when it was written. It tells spies to pass on what they learn by signs or by *gūḍhalekhya*, which its first English translator rendered as “cipher-writing”.

It also tells an envoy to watch for secret writing by others. So it knows both sides of the subject, hiding and reading. It does not explain how the writing worked.

## An art to learn

The **Kamasutra** lists 64 arts worth learning. One is *mlecchita-vikalpa*, the art of understanding and writing in cipher. Again, the text gives no method.

The methods come from a commentary, the *Jayamangala*, usually dated between the 10th and 13th centuries. It describes two, named after Kautilya and Muladeva.

## A cipher you can still use

The Muladeva method, **Muladeviya**, is given as a short verse that lists pairs of letters. Each letter changes places with its partner:

| Letter | Partner |
| --- | --- |
| अ a | क ka |
| ख kha | ग ga |
| घ gha | ङ ṅa |
| च ca | ट ṭa |
| ञ ña | ण ṇa |
| त ta | प pa |
| न na | म ma |
| य ya | श śa |
| र ra | ष ṣa |
| ल la | स sa |

Try मन (*mana*, mind). म becomes न, and न becomes म, so you write नम (*nama*). Do the same again and मन comes back. One rule both hides and reveals.

The method did not stay in books. The editor of a Sanskrit work that quotes the verse adds that a version called *Mulabhadriya* was still used in Kerala by older people when they needed secrecy.

How strong is it? By modern standards, not at all. There is no key, so anyone who knows the verse can read everything. Common letters also stay common, so they can be [found by counting](/learn/introduction/history-before-computers).

## Not everything unusual is secret

In the **katapayadi** system, consonants stand for digits, so a word can stand for a number. ज stands for 8 and य for 1. Digits are read from right to left, so जय (*jaya*, victory) gives 18. Astronomers in Kerala used it to put tables of numbers into verse.

It looks like a cipher, but its purpose was memory, not secrecy. In the words of an earlier lesson, it is [encoding, not encryption](/learn/introduction/encoding-encryption-hashing).

## The twentieth century and after

**1917.** Indian revolutionaries in the United States, with German money, were planning a rising against British rule. Some of their letters were rows of numbers such as `7-11-3`: page 7, line 11, word 3 of a book that both sides owned. Elizebeth and William Friedman worked out the messages without having the book. One clue was that the writer used the same numbers for the same word again and again.

**1942 to 1945.** During the Second World War, an outpost of Britain’s Bletchley Park worked on Japanese military messages from a college on Anand Parbat, a hill in Delhi.

**2002.** Manindra Agrawal, Neeraj Kayal and Nitin Saxena at IIT Kanpur answered an old question: is there a method, always right and provably efficient, to tell whether a number is **prime**, divisible only by 1 and itself? They found one. Large primes matter because public-key systems such as RSA are built from them. In practice, other tests are faster and are used instead, but the proof was a landmark.

## What this history does and does not show

People in India wrote about secret communication long ago, and preserved a real cipher. That is worth knowing. It is not evidence of modern cryptography in ancient times. Ideas such as secret keys of enormous size, public keys and digital signatures came much later.

## Check yourself

<details><summary>Why is Muladeviya weak, even if nobody has guessed that you are using it?</summary><p>It has no key. Once someone learns the method, every message is open, and you cannot fix that by changing a key. Common letters also still stand out.</p></details>

<details><summary>Is katapayadi encryption?</summary><p>No. It is encoding. Anyone who knows the public rule can read the number, and that was the point: it helped people remember.</p></details>

<details><summary>What mistake helped the Friedmans read the letters of 1917?</summary><p>Repetition. The writer reused the same numbers for the same word instead of finding that word elsewhere in the book, which left a pattern.</p></details>

## Sources

- [Mahabharata, Adi Parva, section 147, translated by K. M. Ganguli](https://en.wikisource.org/wiki/The_Mahabharata/Book_1:_Adi_Parva/Section_CXLVII)
- [Arthashastra, Book I, translated by R. Shamasastry](https://en.wikisource.org/wiki/Arthashastra/Book_I)
- [Introduction to the Avantisundarikathasara, with the Muladeviya verse and the note on Kerala](https://ambuda.org/proofing/avntisundriikthaasaarh/13/revision/26509)
- [Wikipedia: Mlecchita vikalpa](https://en.wikipedia.org/wiki/Mlecchita_vikalpa), for the dates and a second copy of the letter pairs
- [Wikipedia: Katapayadi system](https://en.wikipedia.org/wiki/Katapayadi_system)
- [US Army: Friedman testifies in the 1917 trial](https://www.dvidshub.net/news/455772/friedman-testifies-hindu-conspiracy-trial-19-oct-1917)
- [Wikipedia: Wireless Experimental Centre](https://en.wikipedia.org/wiki/Wireless_Experimental_Centre), and the [record of its history at the UK National Archives](https://beta.nationalarchives.gov.uk/catalogue/id/C10959963)
- [Agrawal, Kayal and Saxena, PRIMES is in P](https://annals.math.princeton.edu/2004/160-2/p12)
