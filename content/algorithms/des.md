## History and background

In the early 1970s, the United States government looked for one cipher that all its offices could use to protect data. IBM sent in a design that grew out of its earlier cipher, Lucifer.

The result was the Data Encryption Standard, **DES**. Every step of it was public, so experts everywhere could study it. They asked hard questions at once.

{{demo:des-history}}

## The general algorithm

DES is a **block cipher**: it takes a fixed amount of data and turns it into the same amount of encrypted data. A DES block is 64 **bits**. A bit is a 0 or a 1, and eight of them make a byte, which is enough for one English letter.

The key also has 64 bits, but only 56 of them count.

Every block goes through the same steps:

1. Shuffle the bits. The standard calls this the **initial permutation**, or IP.
2. Cut the block into a left and a right half.
3. Do 16 **rounds** of mixing with the key.
4. Swap the halves, and undo the first shuffle.

{{demo:des-journey}}

## The Feistel network

How can a cipher scramble data so thoroughly and still let Bharat undo it? DES uses a clever arrangement named after Horst Feistel of IBM. In each round, only one half is changed, and the other half is kept as it is.

Every round uses **XOR**, which compares two bits: equal bits give 0, different bits give 1. XOR with the same bits twice brings back what you started with. Press the bits to see it.

{{demo:xor}}

Now watch one round.

{{demo:des-round}}

So decrypting needs no second machine. It does the same rounds with the round keys in the opposite order. The mixing in the middle never has to be undone, so it can be as tangled as the designers like.

### Inside the round function

The mixing is done by the **round function**, often written as f. It takes the 32 bits of the right half and 48 bits of key, and gives back 32 bits.

{{demo:des-mixer}}

### The S-boxes

An **S-box** (substitution box) is a fixed table. Six bits go in and say which row and column to read. Four bits come out.

The rest of DES only moves bits and joins them with XOR. Without the S-boxes, Eve could write the whole cipher as simple equations and solve them for the key. The tables are built so that changing one bit going in always changes at least two bits coming out.

{{demo:des-s-box}}

## Making the round keys

Each round needs its own 48 bits of key. They all come from the one key that Asha and Bharat share. This is called the **key schedule**.

{{demo:des-keys}}

Both halves turn a little further in each round, so a different set of bits is picked each time. After 16 rounds they have turned 28 places. That is one full turn, and they are back where they began.

## The whole machine

Here are all the parts together. The block travels down on the left, and the key feeds each round from the right. Type your own 8 letters, then play it or press any round to see its values.

{{demo:des-machine}}

## Strengths and weaknesses

### What DES does well

- **Small changes spread.** Flip one bit of the message, and after a few rounds about half of all the bits are different. This is called the **avalanche effect**. Nearby messages look unrelated once encrypted.
- **The mixing has held up well.** Decades of study found attacks that need fewer steps than trying every key, but they need huge amounts of data. The best known, **linear cryptanalysis**, needs about 2⁴³ blocks for which Eve has both the message and its encryption. That is more than 8 million million blocks.
- **One design does both jobs.** The same circuit encrypts and decrypts, so only one has to be built.

{{demo:des-avalanche}}

### Where it fails

- **The key is too short.** This is the flaw that ended DES. There are 2⁵⁶ keys, about 72 thousand million million. That sounds like a lot, but the next section shows a machine that gets through them.
- **The block is small too.** After about 2³² blocks with one key, some 4 thousand million, equal encrypted blocks begin to appear by chance, and they give away information. In 2016, the **Sweet32** attack used this against Triple DES on the web.
- **A few keys are bad.** With four **weak keys**, encrypting twice brings the message back. They are easy to avoid.

There is also a mistake that people can make with any block cipher. If each block is encrypted on its own, equal blocks give equal results, and Eve sees the pattern without any key. This way of working is called **ECB**. The workbench at the top of this page does it too, to keep things simple.

{{demo:des-blocks}}

## How Deep Crack broke it

In the 1990s, officials in the United States still said that breaking DES would take huge networks of computers and months of work. The **Electronic Frontier Foundation** (EFF), a civil rights group, set out to show that this was wrong. It built a machine that does nothing but try DES keys. It is known as **Deep Crack**, the name of its chips.

Deep Crack found no secret weakness. It used **brute force**: try a key, look at the result, try the next one. What made it fast was sharing out the work.

1. An ordinary computer divided the keys among many special chips.
2. Each chip held many small search units. One unit tried 2.5 million keys a second.
3. A unit decrypted with its key and checked whether the result could be the message. Nearly every key failed at once.
4. The few keys that passed went back to the computer. It checked them properly and threw out the false alarms.

A small version runs here, in your browser. Try it with 1 chip, then with 16.

{{demo:des-crack}}

### The real search

In July 1998, Deep Crack entered a contest run by the company RSA. Each entrant got a message encrypted with an unknown key.

| | |
| --- | --- |
| Search units at the end | 37,050 |
| Keys tried each second at the end | 92,625 million |
| Keys tried in all | 17,902,806,669,197,312 |
| Share of all keys | about a quarter |
| Time | 56 hours |
| Cost of the project | about 210,000 US dollars |

One unit alone would need about 900 years to try every key. All of them together would need about 9 days, and on average the right key turns up halfway.

In January 1999, Deep Crack worked with **distributed.net**, a large network of volunteers' computers. Together they found another key in 22 hours and 15 minutes.

### What came after

**Triple DES** runs DES three times with two or three keys. It held on for many years, but it is slow and keeps the small block. NIST, the US standards institute, withdrew its standard for it on 1 January 2024. Old data may still be decrypted with it.

**AES** took the place of DES. Its shortest key has 128 bits. Each added bit doubles the work, so that is 2⁷² times as many keys as DES has. A machine like Deep Crack does not come close.

## Check yourself

<details><summary>Why can a Feistel network be undone, even if its round function cannot?</summary><p>Each round leaves one half unchanged. From that half and the round key, Bharat can make the same mixed bits again, and a second XOR cancels the first.</p></details>
<details><summary>A DES key is written with 64 bits. Why does Eve have to try only 2⁵⁶ keys?</summary><p>Eight of the bits are parity bits. DES drops them at the start, so they do not change the result.</p></details>
<details><summary>Did Deep Crack find a mistake in the design of DES?</summary><p>No. It tried keys one after another until one worked. The key was too short for that time.</p></details>

## Sources

- [NIST: FIPS 46-3, Data Encryption Standard, withdrawn 19 May 2005](https://csrc.nist.gov/pubs/fips/46-3/final)
- [J. Orlin Grabbe: The DES Algorithm Illustrated, where the sample key comes from](https://page.math.tu-berlin.de/~kant/teaching/hess/krypto-ws2006/des.htm)
- [Electronic Frontier Foundation: questions and answers about the DES Cracker, 1998](https://w2.eff.org/Privacy/Crypto/Crypto_misc/DESCracker/HTML/19980716_eff_des_faq.html)
- [Electronic Frontier Foundation: press release of 17 July 1998](https://w2.eff.org/Privacy/Crypto/Crypto_misc/DESCracker/HTML/19980716_eff_descracker_pressrel.html)
- [Wikipedia: DES Challenges](https://en.wikipedia.org/wiki/DES_Challenges)
- [Wikipedia: Data Encryption Standard, on linear cryptanalysis and weak keys](https://en.wikipedia.org/wiki/Data_Encryption_Standard)
- [Karthikeyan Bhargavan and Gaëtan Leurent: Sweet32](https://sweet32.info/)
- [NIST: withdrawal of the Triple DES standard, SP 800-67](https://csrc.nist.gov/news/2023/nist-to-withdraw-sp-800-67-rev-2)
