In the twentieth century, codebreaking became a job for mathematicians and machines.

Radio changed everything. An army could now send orders instantly, but the enemy could hear every word. Strong encryption became a daily need, and so did breaking it.

## A timeline

{{demo:timeline-modern}}

## Three big shifts

### From hand to machine

Machines such as Enigma could change the alphabet with every letter typed, far faster than anyone could by hand. Breaking them at scale took machines as well.

It also took many people. Enigma is sometimes told as the story of one genius. In fact, Polish mathematicians solved the military machine in 1932 and shared their work with Britain and France in 1939. Thousands of people at Bletchley Park then built on it, most of them women. How operators used the machines, including their habits and mistakes, helped the codebreakers too.

### From secret craft to public science

For most of history, cryptography belonged to governments. In 1949, Claude Shannon gave it a mathematical foundation and proved what perfect secrecy requires: a truly random key, at least as long as the message, never used again. That is the one-time pad. It cannot be broken when used correctly, and it is rarely practical, because both sides need so much shared key.

In 1977, the United States published DES, a cipher for government and business data, as a standard that anyone could study. The process was not fully open: the National Security Agency was involved, and people were suspicious of its influence and of the short key. AES, the cipher that replaced DES, was chosen much more openly, through an international public competition.

### From shared keys to public keys

Until the 1970s, there was one unavoidable problem. Before two people could write in secret, they had to share a key in secret. That does not work for millions of strangers on the internet.

In 1976, Diffie and Hellman showed that two people can agree on a secret while an eavesdropper listens to the whole conversation. RSA followed a year later, with a key in two halves: one to publish and one to keep. Researchers at the British agency GCHQ had found similar ideas a few years before, but they were not allowed to say so.

Online shopping, software updates and private messaging between strangers all rely on this shift.

## The story continues

Standards age. DES keys became too short. SHA-1 was weakened by years of research and finally broken in public in 2017. In 2024, NIST, the US standards institute, published three major standards designed to withstand quantum computers.

Replacing an old algorithm is a normal part of cryptography, not a failure of it.

## Check yourself

<details><summary>What problem did public-key cryptography solve?</summary><p>Sharing a key. Two people who have never met can now set up a secret over a channel that others can hear.</p></details>

<details><summary>If the one-time pad cannot be broken, why not use it for everything?</summary><p>The key must be random, as long as all your messages together, delivered secretly, and never reused. Sharing that key safely is usually as hard as sharing the message.</p></details>

<details><summary>Why did publishing DES and AES help security?</summary><p>Experts everywhere could look for weaknesses. A design that survives years of open attack deserves more trust than one nobody has been allowed to examine.</p></details>

## Sources

Each event above links to its own source. For the wider story:

- [Diffie and Hellman, New Directions in Cryptography (1976)](https://ee.stanford.edu/~hellman/publications/24.pdf)
- [NIST FIPS 197: Advanced Encryption Standard](https://csrc.nist.gov/pubs/fips/197/final)
- [Bletchley Park: Our story](https://bletchleypark.org.uk/our-story/)
- Simon Singh, *The Code Book* (1999)
