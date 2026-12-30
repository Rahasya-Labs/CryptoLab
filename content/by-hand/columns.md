The rod had only a handful of keys. Can one ordinary word give Asha and Bharat many more?

## A word that sets the order

Asha and Bharat agree on a keyword, say MANGO. Asha writes her message in rows of five letters, one column under each letter of the word.

Then she reads the columns, but not from left to right. She takes them in the alphabetical order of the keyword’s letters: first the column under A, then G, M, N and O.

If a letter appears twice in the keyword, the left one goes first. This is **columnar transposition**.

{{demo:columns}}

Bharat knows the word, so he knows how many columns there are and in which order they were read. He writes the ciphertext back into its columns and reads across.

## Why a word is a good key

Five columns can be read in 5 × 4 × 3 × 2 × 1 = 120 different orders. Ten columns can be read in 3,628,800. That is far better than a rod with eight sizes, and Asha only has to remember one word. She needs no tool that a guard might find.

A word is also a weakness. People choose words they know, so Eve can try a list of common words long before she tries every order.

## How it fails

Eve does not need the whole order at once. She can find it piece by piece.

1. **She counts the letters.** They look like ordinary English, so she knows that they were moved.
2. **She guesses the number of columns** and writes the ciphertext into columns of that height.
3. **She puts two columns side by side** and reads the pairs across. In English, some pairs are common, such as TH, HE, IN and ER. Others, such as HJ or QT, almost never appear.
4. When most pairs look natural, those two columns were probably neighbours. She adds a third column, and then a fourth, until words appear.

Each step tells her whether she is getting closer. That is what makes the cipher weak. With a good cipher, a guess that is almost right looks exactly as wrong as any other guess.

**Status: broken.** Moving the letters twice, with two different keywords, makes this attack much harder. It is still not something to protect a real secret with.

## Patterns are the real enemy

You have now seen two kinds of failure. The rod had too few keys. The columns have plenty, but they leave patterns that guide the attacker. Keep both in mind. Every cipher in this course has to pass both tests.

Before we go on to replacing letters, there is a transposition from India that was made for beauty instead of secrecy.

## Check yourself

<details><summary>The keyword is RAVI. In which order are the four columns read?</summary><p>A, I, R, V. That is column 2, column 4, column 1 and column 3.</p></details>

<details><summary>Ten columns can be ordered in more than three million ways. Why does Eve not have to try them all?</summary><p>She can test two columns at a time by looking for common letter pairs. Each correct pair is a step towards the full order.</p></details>

<details><summary>Why is a keyword easier to use than a random order of columns, and what does it cost?</summary><p>It is easy to remember, so nothing has to be written down. But people choose familiar words, and Eve can try those first.</p></details>

## Sources

- [Wikipedia: Transposition cipher, the source of the examples we test our code with](https://en.wikipedia.org/wiki/Transposition_cipher)
- [Peter Norvig: English letter frequency counts, including pairs of letters](https://norvig.com/mayzner.html)
