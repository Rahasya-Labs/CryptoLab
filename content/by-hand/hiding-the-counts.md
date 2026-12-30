Counting breaks a cipher because every E wears the same disguise. So what happens if E gets eleven disguises?

## Several signs for one letter

Asha replaces letters with numbers from 00 to 99. Common letters get many numbers and rare letters get one. E has eleven, T has nine and Z has a single one.

Each time she writes an E, she takes a different number from its list. Bharat has the same list. Whichever number he sees, he knows that it means E.

This is a **homophonic cipher**. The numbers that stand for one letter are its *homophones*, from Greek words for “same sound”.

{{demo:homophones}}

In our practice message, E appears 58 times. In the ciphertext, no number appears more than 8 times. The tall bars are gone, and simple counting has little to hold on to.

The earliest example known in the West was made in Mantua, in Italy. The Arab scholar Ibn al-Durayhim had already described a related idea in the 14th century.

## Names and common words

Some words give a message away by themselves, such as the name of a king or a city. So secretaries added special signs for whole words. A list with both parts, a cipher alphabet and a small dictionary, is called a **nomenclator**.

This also saves time, since a long name becomes one sign. The cost is a bigger secret. A keyword fits in your memory. A nomenclator is a sheet of paper, and paper can be stolen or copied.

## Letters that waited over 400 years

**Mary Stuart**, Queen of Scots, was held captive in England. Between 1578 and 1584 she sent secret letters, most of them to the French ambassador. Her cipher had several signs for common letters, and more signs for frequent words and parts of words.

Many of these letters were thought to be lost. In fact, they were in the national library of France, and nobody knew whose they were. In 2023, three researchers, George Lasry, Norbert Biermann and Satoshi Tomokiyo, announced that they had broken the cipher and read more than 50 of them. They began with a computer and worked through the meaning of the signs in stages.

## How it fails

Flat counts hide single letters. They do not hide everything:

- **Pairs and words remain.** Q is still followed by U. Whichever sign is used, the signs around it follow the habits of the language.
- **Long use helps the attacker.** The more messages use one list, the more there is to compare.
- **People are predictable.** A tired writer takes the same favourite number for E each time, and the count comes back.
- **The list itself can leak.**

**Status: broken.** By hand it is hard work. For a computer it is practical, as Mary Stuart’s letters show.

## Where this leads

Look back at the section. Moving letters kept the counts. Replacing letters kept the counts under new names. Homophones flattened the counts but kept the patterns between letters.

All of them share one flaw: the rule stays the same from the first letter to the last. The next idea changes the whole alphabet with every letter. In Section 3 you will use it, and see how it fell. That section is being prepared.

## Check yourself

<details><summary>Why does E get more numbers than Z?</summary><p>E is far more common. Sharing its many appearances among eleven numbers makes each number about as rare as the number for a rare letter.</p></details>

<details><summary>Asha has a perfect list but always uses the first number for E. What has she lost?</summary><p>Everything the list was for. E has a single disguise again, and counting will find it.</p></details>

<details><summary>What does a nomenclator add to a cipher alphabet, and what does it cost?</summary><p>It adds signs for whole words and names, which hides them and saves time. The cost is a longer secret that must be written down and kept safe.</p></details>

## Sources

- [Lasry, Biermann and Tomokiyo: Deciphering Mary Stuart’s lost letters from 1578–1584, Cryptologia 47, 2023](https://doi.org/10.1080/01611194.2022.2160677)
- [Scientific American: how the letters of Mary, Queen of Scots, were deciphered](https://www.scientificamerican.com/article/scientists-decipher-50-letters-from-mary-queen-of-scotts-before-her-beheading1/)
- [A paper on the Zodiac cipher, with a short history of homophonic ciphers](https://arxiv.org/pdf/2403.17350)
