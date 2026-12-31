# Contributing to CryptoLab

Small, focused contributions are the most useful: fixing a typo, correcting an explanation, adding a test vector, improving accessibility or reviewing a translation.

## Report a problem

Open an issue in this repository's issue tracker.

- **Something is broken:** say what you did, what you expected, what happened, and which browser and device you used.
- **An explanation is wrong:** quote the text and link to a source, preferably the standard itself (NIST FIPS or RFC).

Never include real passwords, keys or private data in an issue. Report a security problem privately: see [SECURITY.md](SECURITY.md).

Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).

## Make a change

1. For anything larger than a small fix, open an issue first so the approach can be agreed.
2. Set up the project by following the [README](README.md#run-it-locally).
3. Create a branch and make your change.
4. Run the checks:

   ```sh
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   trunk build
   ```

5. Open a pull request that explains what changed and why. GitHub runs the same checks on it, and also looks at spelling, accessibility, libraries and security. If the spelling check stops on a cipher example, add the word to `.typos.toml`.

## Guidelines

**Algorithms.** Follow the published standard and name the section you used. Test against published test vectors. Keep algorithm code in `src/algorithms/`, separate from the interface.

**The algorithm pages.** `/algorithms` shows the ciphers in `src/algorithms/hand/`, which the owner writes by hand. To put one on the site, add an entry to `src/library.rs` and its address to `.github/build-pages.sh`.

**Design.** The `/design` page shows every colour, component and movement, working. Build from it, and add anything new there first.

- The look is Indian and Hindu: haldi and kumkum colours, kolam, temple borders, diyas. Where that does not fit, keep it plainly scientific. Please do not bring in the look of other cultures or religions.
- Open an issue before starting a new visual direction or drawing a new figure from a story, so that it can be agreed first.
- Treat sacred symbols with respect. Never put them on buttons, warnings or broken ciphers.
- Pages must work at 360 px and fill a 1920 px screen, in both themes, by keyboard and with reduced motion. Text needs a contrast of at least 4.5:1, and colour must never be the only signal.

**Lessons.** Lesson text lives in `content/` as Markdown. The build turns it into HTML, so readers do not download a Markdown parser. End each lesson with three self-check questions and its sources. To add a demo, put a marker such as `{{demo:shift}}` on its own line.

**Security.** This is teaching code. Do not present it as safe for real data, and do not log, store or send anything a user types.

**Translations.** Keep standard terms such as *plaintext*, *key* and *nonce*, and explain them in the target language. Label machine-assisted drafts; they need human review before publication.

**Cultural examples.** Stories and daily-life examples are welcome as analogies. Follow each one with the plain technical explanation, and do not claim that old stories describe modern cryptography.

**Dependencies.** Add one only when it is clearly needed. Check that it is maintained and that its licence is compatible with MIT.

By contributing, you agree that your work is released under the [MIT licence](LICENSE).
