People hid messages long before they had computers, or even paper.

Rulers, soldiers, spies, merchants and lovers all had reasons to keep their words private. For most of history, both the writing and the breaking were done by hand.

## Two basic ideas

Nearly all of these methods do one of two things.

- **Transposition** moves the letters around. `NAMASTE` might become `NMSEAAT`. The letters are the same, in a different order.
- **Substitution** replaces the letters with others. With a shift of three, `NAMASTE` becomes `QDPDVWH`. The order is the same, but the letters are different.

A cipher wheel does substitution for you. The outer ring holds the normal alphabet, and turning the inner ring sets the key.

{{demo:cipher-wheel}}

Modern ciphers still combine these two ideas, repeated many times over.

## A timeline

Events marked **Debated** are ones where historians disagree about what happened or what it meant. Old stories about codes are often repeated with more confidence than the evidence allows.

{{demo:timeline-early}}

## What about India?

The Arthashastra and the Kamasutra both mention secret writing, and a later commentary preserves a cipher that you can still use. That story has its own lesson: [Secret writing in India](/learn/introduction/secret-writing-in-india).

## The turning point: counting letters

For centuries, swapping each letter for another must have seemed very safe. With 26 letters there are more than 400 million billion billion possible swaps.

Around 850, al-Kindi showed that you do not have to try them. In any language, some letters appear more often than others. In ordinary English text, E is usually the most common. If every E has become X, then X is now common instead. Count the letters, compare them with normal text, and the disguise begins to slip.

This is **frequency analysis**. From then on, codemakers and codebreakers pushed each other forward. Ciphers that switched between several alphabets, such as Bellaso’s in 1553, flattened the counts. Kasiski’s method of 1863 found the repeating pattern underneath.

By the 1880s, the telegraph was carrying huge numbers of messages, and Kerckhoffs asked what a good cipher should be. His answer still guides the field, and [a later lesson](/learn/introduction/what-makes-a-cipher-strong) is built on it.

In [Section 2](/learn/by-hand/hiding-a-message), you will use some of these ciphers yourself, and then break them.

## Check yourself

<details><summary>LISTEN becomes SILENT. Is that transposition or substitution?</summary><p>Transposition. The same letters appear in a different order.</p></details>

<details><summary>Why does frequency analysis work even though there is a huge number of possible keys?</summary><p>It never tries the keys. It uses a pattern that survives encryption: common letters are still common after they are swapped.</p></details>

<details><summary>Why is the Egyptian example marked “Debated”?</summary><p>The unusual signs are real, but their purpose is not certain. They may have been meant to look impressive rather than to keep something secret.</p></details>

## Sources

Each event above links to its own source. For the wider story:

- [Arthashastra, Book I, translated by R. Shamasastry](https://en.wikisource.org/wiki/Arthashastra/Book_I)
- [Wikipedia: Mlecchita vikalpa](https://en.wikipedia.org/wiki/Mlecchita_vikalpa)
- David Kahn, *The Codebreakers* (1967; revised 1996)
- Simon Singh, *The Code Book* (1999)
