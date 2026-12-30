There are more mixed alphabets than Eve could ever try. You are going to break one anyway, in a few minutes, without trying a single key.

## An idea from Baghdad

Around 850, the scholar **al-Kindi** wrote down how to do it. His method has three steps:

1. Take an ordinary text in the same language and count its letters. Find the most common letter, the second most common, and so on.
2. Count the signs in the secret message in the same way.
3. Match them. The most common sign probably stands for the most common letter.

It works because a substitution cipher changes what a letter looks like, but not **how often** it appears. This is called **frequency analysis**.

In a very large collection of English text, about 12 letters in every 100 are E. T makes up about 9, and A about 8. Q and Z hardly appear at all.

## Break this message

Here is a real ciphertext. Every letter was swapped for another, and the spaces were left in.

{{demo:workbench}}

If you do not know where to begin, try this:

- **Start with the most common letters.** N is seen 58 times and R 46 times. What are the two most common letters in English?
- **Look for short words.** `RDN` appears again and again. Which three-letter word does English use most?
- **A letter standing alone** is usually A or I. Find `Y` in the message.
- **Two equal letters in a row**, as in `DEHHQ`, are often LL, EE, SS or TT.
- **Guess whole words.** When you have a few letters, a word with one gap often fills itself in. Each new letter then helps everywhere else.

A wrong guess is not a disaster. It makes nonsense somewhere, and you go back and change it.

## Why the counts do not match exactly

Compare the two charts. In ordinary English, O comes fourth. In this message it is only seventh. Al-Kindi’s matching is a **starting point**, not an answer.

The shorter the message, the less you can trust the counts. In a message of ten letters, E may not appear at all. Your sample of the language must be long as well. Al-Kindi advised enough ordinary text to fill a page.

The language matters too. Hindi, Tamil and French each have their own common letters. An attacker who guesses the wrong language compares with the wrong chart.

## What went wrong with the cipher

The key space was enormous, and it did not matter. You never searched it. You used the patterns that the cipher left behind, and each correct letter made the next one easier.

This is why a modern cipher must do more than have many keys. Its output should look random, with nothing worth counting.

**Status: broken.** Simple substitution is now a newspaper puzzle.

Codemakers did not give up. If counting is the attack, they thought, then let us spoil the counts.

## Check yourself

<details><summary>Asha removes the spaces from her ciphertext. Does that stop the attack?</summary><p>No. It hides short words, which makes the work slower, but the letter counts are the same.</p></details>

<details><summary>Why is a message of 20 letters harder to break than one of 300?</summary><p>There is too little to count. In a short message, the most common letter may not be E, and few words repeat.</p></details>

<details><summary>A ciphertext has the same letter counts as ordinary English: many E’s, many T’s, few Q’s. Which kind of cipher made it?</summary><p>Probably a transposition. The letters were moved, not replaced.</p></details>

## Sources

- [Muslim Heritage: Al-Kindi and cryptography, with his method in translation](https://muslimheritage.com/al-kindi-cryptography/)
- [History of Information: Al-Kindi writes the first treatise on cryptanalysis, about 850](https://www.historyofinformation.com/detail.php?entryid=3605)
- [Peter Norvig: English letter frequencies, counted from 3.5 million million letters](https://norvig.com/mayzner.html)
