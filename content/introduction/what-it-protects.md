A message arrives: “Send ₹5,000 to this account.” What would you need to know before trusting it?

Perhaps you want to know who else has read it. More urgently, you want to know who wrote it, and whether someone changed the account number on the way. Those are different questions, and cryptography answers them with different tools.

## Four promises

**Confidentiality: only the right people can read it.** Without it, anyone on the path can read your messages. Encryption provides this.

**Integrity: nobody changed it unnoticed.** Without it, someone could turn ₹5,000 into ₹50,000. Note the word *unnoticed*. Cryptography cannot stop a message being altered, but it can make the change obvious.

**Authentication: it came from who it claims.** Without it, anyone could write to you pretending to be your bank.

**Non-repudiation: the sender cannot credibly deny it later.** Digital signatures support this, because they are made with a **private key**, a secret that only the signer should hold. In real disputes, the law and how well the key was guarded matter too.

## Encryption alone is not enough

It is tempting to think that a scrambled message must also be a safe one. It is not. With some ciphers, an attacker who cannot read a message can still change it in a useful way. That is why modern systems combine encryption with an integrity check.

## A story to remember it by

In the Ramayana, Hanuman is sent for the Sanjeevani herb and brings back the whole mountain, so that the right herb is certain to arrive. What matters is that the correct thing arrives, complete.

*That is only an analogy.* In technical terms, integrity does not come from trusting the messenger. The receiver runs a calculation on the data and compares the result with a value that an attacker could not have forged. If the data has changed, the check fails.

## A second story: Rama’s ring

Later in the same epic comes a different question. Sita is a prisoner in Lanka, and a stranger says that he comes from Rama. Why should she believe him?

{{demo:hanuman}}

*This too is only an analogy.* The ring answers “who sent this?”, which is **authentication**. But a ring can be stolen or copied, and it says nothing about the words that come with it. A digital signature does better. It is calculated from the message itself with the sender’s private key, so it fails if even one letter changes, and it cannot be moved to another message.

## What cryptography cannot do

- **It cannot judge honesty.** A website run by a criminal can have a perfectly encrypted connection. A padlock, or `https` in the address, tells you that the connection is protected, not that the owner is trustworthy.
- **It cannot protect an infected device.** Your phone has to decrypt a message to show it to you. Malware on the phone can read it then.
- **It does not hide everything.** An observer may still see that you contacted someone, when, and how much data you sent. This is called **metadata**.
- **It cannot fix a lost or stolen key.** Whoever has the key has the access.

## Where you already use it

When you open a page whose address starts with `https`, your connection is encrypted and checked for changes, and the site proves it controls that address. Many messaging apps encrypt messages so that only the people in the chat can read them. Phones and computers check digital signatures before installing system updates.

## Check yourself

<details><summary>A file is encrypted, but nothing checks whether it was changed. Which promise is missing?</summary><p>Integrity, and with it authentication. An attacker may be able to alter the file without being detected.</p></details>

<details><summary>A site’s address starts with <code>https</code>. Is it safe to enter your card details?</summary><p>Not for that reason alone. It means that the connection to that address is protected. You still need to check that the address is the right one and that you trust whoever runs it.</p></details>

<details><summary>Why does an encrypted chat still reveal something about you?</summary><p>Because of metadata: who you talk to, when, how often, and how much data moves.</p></details>

## Sources

- [NIST SP 800-175B: Guideline for Using Cryptographic Standards](https://csrc.nist.gov/pubs/sp/800/175/b/r1/final)
- [NIST glossary: non-repudiation](https://csrc.nist.gov/glossary/term/non_repudiation)
- [Ramayana, translated by Ralph T. H. Griffith: “The Ring” and “Ráma’s Ring”](https://www.gutenberg.org/ebooks/24869)
- [RFC 9846: TLS 1.3 (2026)](https://datatracker.ietf.org/doc/html/rfc9846)
