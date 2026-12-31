You want to send a private message, but it has to pass through people you do not trust. How do you stop them reading it?

You could hide the message. You could hope nobody looks. Or you could change it so that anyone may look, but only the right person can understand it. That last idea is **encryption**, and it is where cryptography begins.

## One message, start to finish

Asha wants to tell Bharat something. Eve can see everything that travels between them.

1. Asha writes her message in the normal way. This readable form is the **plaintext**.
2. She scrambles it using a method and a **key**. The key is a small piece of secret information that controls the scrambling. This step is **encryption**.
3. The scrambled result is the **ciphertext**. Eve can copy it, but it makes no sense to her.
4. Bharat has the key. He reverses the scrambling and reads the plaintext. This step is **decryption**.

A method for encrypting and decrypting is called a **cipher**. English textbooks usually name these people Alice, Bob and Eve. The names are different here, but the roles are the same: a sender, a receiver and an eavesdropper.

Follow one message below. Then turn encryption off, send it again, and see what Eve gets.

{{demo:send-message}}

That demo uses AES, a modern cipher that you will meet later. The idea of a key is easier to see in a much older and simpler cipher, which shifts every letter along the alphabet.

{{demo:shift}}

A letter shifted past Z starts again at A. That way of counting is called [modular arithmetic](/maths/modular-arithmetic).

Change the key and the ciphertext changes, although the method stays the same. That is the job of a key: many people can use one method, and each pair keeps its own secret.

## A story to remember it by

In many stories, the sage Narada travels between worlds carrying news. Imagine giving him a message that you would rather he did not read, or repeat.

*That is only an analogy.* In technical terms, Narada is an **untrusted channel**: the network, the Wi-Fi in a café, or the company that carries your data. Encryption does not make the channel honest, and it does not guarantee that the message arrives. It protects what the message says while the channel carries it.

## Three related words

- **Cryptography** is making protections, such as ciphers.
- **Cryptanalysis** is studying how to break them.
- **Cryptology** covers both.

They depend on each other. A cipher earns trust only after skilled people have tried hard to break it and failed.

## More than secret messages

Today, cryptography does more than keep secrets. It can show that a file has not been altered, that a website is the one it claims to be, and that a message came from a particular sender. [The next lesson](/learn/introduction/what-it-protects) looks at each of these jobs.

One warning about vocabulary: “crypto” is often used to mean cryptocurrency. Cryptocurrencies use cryptography, but cryptography is far older and far broader.

## Check yourself

<details><summary>Eve copies the ciphertext but does not have the key. What has she learned?</summary><p>With a strong cipher, nothing about what the message says. She does know that a message was sent, when, and roughly how long it is.</p></details>

<details><summary>What is the difference between a cipher and a key?</summary><p>The cipher is the method. The key is the secret value that controls it. Many people can share a method while each pair uses a different key.</p></details>

<details><summary>In the alphabet demo, what happens with key 0?</summary><p>Nothing changes. The letters shift by zero places, so the “ciphertext” is the plaintext. Some keys are useless.</p></details>

## Sources

- [NIST SP 800-175B: Guideline for Using Cryptographic Standards](https://csrc.nist.gov/pubs/sp/800/175/b/r1/final)
- [NIST glossary of security terms](https://csrc.nist.gov/glossary)
