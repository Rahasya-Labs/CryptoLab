Your browser does several different kinds of cryptography each time it opens a secure page.

No single tool does everything. Modern systems combine a few kinds, each with a clear job.

## The main tools

**Shared-key encryption.** The same key encrypts and decrypts. It is fast, so it handles almost all actual data. Also called *symmetric* encryption. Current examples: AES and ChaCha20.

**Hash functions.** They turn any data into a short fingerprint, with no key. They are used inside many other tools. Current examples: SHA-256 and SHA-3.

**Message authentication.** A short tag, made with a shared key, that shows a message was not changed and came from someone who has the key. Modern encryption often includes this step, and is then called *authenticated encryption*. Examples: HMAC and AES-GCM.

**Key exchange.** Two sides agree on a shared secret while others listen. Examples: elliptic-curve Diffie–Hellman and ML-KEM.

**Digital signatures.** The signer uses a private key, and anyone with the matching public key can check the result. Unlike a shared-key tag, it can convince people who were not part of the conversation. Examples: RSA signatures, ECDSA and ML-DSA.

## How they work together

Here is a simplified view of what happens when you open a secure page.

1. Your browser and the server use **key exchange** to create a shared secret.
2. Both sides use a **hash function** to turn that secret into encryption keys.
3. The server sends a **certificate**: a statement, signed by an organisation your browser trusts, that links a public key to an address. It adds its own **digital signature**, to prove that it holds the matching private key.
4. Your browser checks both. If a check fails, it warns you.
5. The page travels under **authenticated encryption**, so nobody on the path can read it or change it unnoticed.

Public-key tools solve the problem of meeting a stranger. Shared-key tools then do the heavy work quickly.

## What about quantum computers?

A large, reliable quantum computer could break the public-key methods in common use today, including RSA and elliptic curves. No publicly known machine can do this now.

Shared-key encryption and hashing are affected far less. Larger keys or outputs are generally considered enough.

There is still a reason to act early. Someone could record encrypted traffic today and decrypt it years later. In 2024, NIST published three post-quantum standards: ML-KEM for setting up shared keys, and ML-DSA and SLH-DSA for signatures. They run on ordinary computers. NIST plans to discourage the older public-key methods after 2030 and disallow them in its standards after 2035. The most sensitive US government systems must move sooner.

> **A note from December 2026:** the US National Security Agency urged a faster move to post-quantum methods, citing new research that affects some systems in use today. US agencies also said there was no immediate and widespread threat. The affected methods had not been named when this lesson was written, so check for newer guidance.

## What you know now

- Encryption keeps content secret. Other tools show that it is genuine and unchanged.
- Encoding is not encryption, and a hash cannot be reversed.
- Ciphers fall to clever patterns as well as to brute force.
- The key should be the only secret.
- Real systems combine several tools.

Next comes Section 2, on [writing in secret by hand](/learn/by-hand/hiding-a-message): the ciphers people used before computers, and how to break them.

## Check yourself

<details><summary>Why do secure connections use both public-key and shared-key cryptography?</summary><p>Public-key methods let strangers set up a secret, but they are slow. Shared-key encryption is fast but needs a shared key first. Together they solve both problems.</p></details>

<details><summary>Asha and Bharat share a key and use it to tag messages. Can Bharat prove to a judge that Asha wrote one of them?</summary><p>Not with the tag alone. Bharat has the same key, so he could have made it himself. A digital signature avoids this, because only Asha has her private key.</p></details>

<details><summary>Do you need a quantum computer to use post-quantum cryptography?</summary><p>No. It runs on ordinary computers. “Post-quantum” means it is designed to resist attackers who have a quantum computer.</p></details>

## Sources

- [RFC 9846: TLS 1.3 (2026)](https://datatracker.ietf.org/doc/html/rfc9846)
- [NIST SP 800-175B: Guideline for Using Cryptographic Standards](https://csrc.nist.gov/pubs/sp/800/175/b/r1/final)
- [NIST: first three post-quantum standards (2024)](https://www.nist.gov/news-events/news/2024/08/nist-releases-first-3-finalized-post-quantum-encryption-standards)
- [NIST IR 8547: Transition to Post-Quantum Cryptography Standards](https://nvlpubs.nist.gov/nistpubs/ir/2026/NIST.IR.8547.pdf)
- [Bruce Schneier: NSA urging rapid transition to post-quantum cryptography (December 2026)](https://www.schneier.com/blog/archives/2026/12/nsa-urging-transition.html)
- [CSO: NSA urges immediate post-quantum shift (December 2026)](https://www.csoonline.com/article/4256210/nsa-urges-immediate-post-quantum-shift-after-ai-labs-report-cryptography-breakthroughs.html)
