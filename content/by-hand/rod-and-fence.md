`MEMETE` holds every letter of “meet me”. Nothing was added and nothing was changed. So where did the message go?

## Same letters, new places

There are two basic ways to disguise writing. You can replace the letters, as [the shift cipher](/learn/introduction/what-is-cryptography) does. Or you can keep them and move them around. Moving them is called **transposition**.

To undo it, the reader must know how the letters were moved. That rule, or a number inside it, is the key.

## Writing along a rod

Wind a long strip of leather around a rod, so that its edges touch. Write your message in rows along the rod. Now unwind the strip. Letters that were neighbours along the rod are far apart on the strip.

Bharat winds the strip around a rod of the same thickness, and the rows line up again. The key is the number of rows that fit around the rod.

This tool is called a **scytale** (say “SKIT-uh-lee”).

{{demo:scytale}}

Did the soldiers of ancient Sparta really send secrets this way? **Historians disagree.** Ancient writers of a later time describe it. Some modern scholars point out that the word simply means “stick”, and argue that the rod was not a cipher tool at all. A detailed study from 2020 goes through the ancient sources and argues that it could have been one. The cipher works either way. The story around it is what is debated.

## Writing in a zigzag

You do not need a rod. Write the letters down and up in a zigzag, like the rails of a wooden fence, then read one row after another. This is the **rail fence** cipher. Its key is the number of rails.

`MEMETE`, from the start of this lesson, is “meet me” on two rails.

{{demo:rail-fence}}

## How it fails

Look at the lists under both demos. Eve does not know the key, but there are only a few sizes to try. One line in the list is ordinary English, and that is the message.

A longer message does not help much. It allows more sizes, but a person can still try them in minutes. This is the same weakness as the shift cipher: **too few keys**.

There is a second clue. The letters themselves never changed, so a long message still has as many E’s and T’s as any other English text. That tells Eve that letters were moved and not replaced. She knows which kind of cipher to attack before she starts.

**Status: broken.** Fine for a puzzle, never for a real secret.

But moving letters is not a useless idea. Modern ciphers such as AES also move data around in every round. They mix it with replacing and with a key, and repeat it many times. On its own, moving is weak. As one part of something larger, it matters.

## Check yourself

<details><summary>How can you tell that a long message was made by moving letters and not by replacing them?</summary><p>Count them. If E, T and A are still the most common, as in ordinary English, the letters were probably only moved.</p></details>

<details><summary>What is the key of a rail fence cipher?</summary><p>The number of rails. Asha and Bharat must agree on it, and Eve can simply try them all.</p></details>

<details><summary>Asha uses two rails and then two rails again on the result. Has she made the key secret?</summary><p>Not really. Eve can also try pairs of sizes. There are more of them, but still few enough to check quickly.</p></details>

## Sources

- [Martine Diepenbroek: Myths and Histories of the Spartan scytale, University of Bristol, 2020. It also sets out the arguments of those who disagree](https://research-information.bris.ac.uk/ws/files/263833703/Myths_and_Histories_of_the_Spartan_scytale_29_11_2020.pdf)
- [Wikipedia: Rail fence cipher, the source of the example we test our code with](https://en.wikipedia.org/wiki/Rail_fence_cipher)
- [NIST FIPS 197: Advanced Encryption Standard, on moving bytes with ShiftRows](https://csrc.nist.gov/pubs/fips/197/final)
