# CryptoLab

[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/19115/badge)](https://www.bestpractices.dev/projects/19115)

**Learn. Visualize. Experiment. Understand.**

*Cryptography ko samjho. Apni bhasha mein. Apne examples ke saath.*

CryptoLab is an open-source platform for learning how cryptographic algorithms work, through clear explanations and step-by-step visualizations. It is written in Rust with [Leptos](https://leptos.dev) and runs entirely in the browser as WebAssembly.

> **For learning only.** The code here exposes the internal steps of algorithms so they can be studied. It has not been audited. Do not use it to protect real data.

**Read it online:** <https://rahasya-labs.github.io/CryptoLab/>

## Status

Early development. The first section, an introduction to cryptography, is ready to read. Next come the ciphers used before computers, then modern cryptography, public keys and real systems, and post-quantum cryptography.

## Run it locally

1. Install Rust with [rustup](https://rustup.rs). The WebAssembly target is installed automatically from `rust-toolchain.toml`.
2. Install [Trunk](https://trunkrs.dev), which builds and serves the app:

   ```sh
   cargo install --locked trunk
   ```

3. Clone this repository, then from its folder run:

   ```sh
   trunk serve
   ```

4. Open <http://localhost:8088>. The page reloads when you change the code. To use another port, run `trunk serve --port 3000`.

The first build compiles all dependencies and takes longer than later ones.

## Test and build

```sh
cargo test
trunk build --release
```

The release build is written to `dist/`. When hosting it, serve `index.html` for unknown paths so that links such as `/algorithms/caesar` open directly.

Every change to `main` is published to GitHub Pages by `.github/build-pages.sh`, which builds the site for a folder instead of the root.

## Code layout

| Path | Contents |
| --- | --- |
| `src/app.rs` | Routes and page frame |
| `src/pages/` | One file per page |
| `src/components/` | Shared interface parts |
| `content/` | Lesson text in Markdown |
| `src/lessons/` | Lesson order, history timeline and Markdown rendering |
| `src/algorithms/` | Algorithm models and their tests, with no interface code. `hand/` holds the ciphers on the `/algorithms` pages |
| `src/library.rs` | The list of algorithms on the `/algorithms` pages |
| `assets/` | Styles and icon |

## Contributing

Bug reports, corrections, translations and code are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

[MIT](LICENSE)
