The safest secret is one that nobody knows is there. So why encrypt anything? Why not just hide it?

## Hidden in plain sight

The Greek historian Herodotus tells of a warning sent past enemy guards. Writing tablets of the time were wooden boards covered with wax. **Demaratus** scraped the wax off, wrote on the bare wood, and poured fresh wax over it. The guards saw a blank tablet. The people who received it were puzzled too, until Gorgo, a queen of Sparta, told them to scrape off the wax.

His second story needs more patience. **Histiaeus** shaved the head of a trusted slave, pricked a message into his skin, and waited for the hair to grow back. The man then travelled past the guards with one instruction: ask the person you meet to shave your head.

Hiding the fact that a message exists is called **steganography**, from Greek words for “covered writing”. You met it briefly in [an earlier lesson](/learn/introduction/encoding-encryption-hashing).

## Ink that waits for heat

Lemon juice dries almost invisibly on paper. When the paper is warmed, the juice turns brown and the writing appears. Heat breaks down the citric acid, and what is left reacts with oxygen in the air.

If you try it, use a hairdryer, not a flame, and ask an adult to help.

## Words inside words

You can also hide a message inside an ordinary one. The writer and the reader agree which letters count, such as the first letter of every word.

{{demo:first-letters}}

It is harder than it looks. The note must sound natural, and a longer secret needs a much longer note.

## How it fails

In 1915, during the First World War, British investigators searched the homes of two suspected German spies. They found pieces of lemon. In the trials that followed, the fruit was part of the evidence, and both were convicted.

That is the weakness of hiding. Once someone suspects the method, nothing protects the message. A guard who has heard of wax tablets will scrape every tablet. A reader who tries first letters will find your word in seconds.

There is no key to change, either. When the trick is known, it is finished for everyone who uses it.

**Status: historical.** Hiding is still studied and used, for example to place invisible marks in pictures. But it does not replace encryption. The two can work together: encrypt the message first, then hide the result. Whoever finds it still cannot read it.

The rest of this section is about messages that Eve can see but cannot read.

## Check yourself

<details><summary>Eve finds a blank-looking page and warms it. Your message in lemon juice appears. What would have protected it?</summary><p>Encrypting it before writing it down. Hiding only works until someone looks in the right place.</p></details>

<details><summary>Is the first-letter trick encryption?</summary><p>No. It is steganography. The letters are not changed, only surrounded by others, and there is no key.</p></details>

<details><summary>Why do longer secrets make hiding harder?</summary><p>Each hidden letter needs a whole word around it, and the note must still sound natural. The more you hide, the stranger the cover looks.</p></details>

## Sources

- [Herodotus, The Histories, books 5 and 7, translated by G. C. Macaulay](https://www.gutenberg.org/ebooks/2456)
- [University of Oxford, Department of Chemistry: Secret Stoppers, on how lemon juice ink works](https://www.chem.ox.ac.uk/files/secretstopperspdf)
- [American Association of Chemistry Teachers: The chemistry of deception, with the trials of 1915](https://teachchemistry.org/pdf/2023/02/13/09/24/43/0c5bf36a-e015-4727-a6b0-b704880f4c2b/the-chemistry-of-deception-how-invisible-ink-fueled-espionage-and-other-trickery-throughout-history.pdf)
