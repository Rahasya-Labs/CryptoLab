use leptos::prelude::*;
use leptos_meta::Title;

use crate::components::callout::Callout;

#[component]
pub fn AesPage() -> impl IntoView {
    view! {
        <Title text="AES" />
        <article class="container page">
            <h1>"AES: Advanced Encryption Standard"</h1>
            <Callout>
                "This module is being built. The step-by-step visualization is not ready yet."
            </Callout>
            <p>
                "AES is a symmetric block cipher: the same secret key encrypts and decrypts, and data is processed in blocks of 128 bits (16 bytes)."
            </p>
            <table class="facts">
                <caption>"Longer keys use more rounds"</caption>
                <thead>
                    <tr>
                        <th scope="col">"Variant"</th>
                        <th scope="col">"Key size"</th>
                        <th scope="col">"Rounds"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <th scope="row">"AES-128"</th>
                        <td>"128 bits"</td>
                        <td>"10"</td>
                    </tr>
                    <tr>
                        <th scope="row">"AES-192"</th>
                        <td>"192 bits"</td>
                        <td>"12"</td>
                    </tr>
                    <tr>
                        <th scope="row">"AES-256"</th>
                        <td>"256 bits"</td>
                        <td>"14"</td>
                    </tr>
                </tbody>
            </table>
            <h2>"What you will be able to do here"</h2>
            <ul>
                <li>"Step through SubBytes, ShiftRows, MixColumns and AddRoundKey."</li>
                <li>"Inspect the state matrix before and after each step."</li>
                <li>"See why the final round leaves out MixColumns."</li>
            </ul>
            <p>
                "Until then, the primary reference is "
                <a href="https://csrc.nist.gov/pubs/fips/197/final">"NIST FIPS 197"</a> "."
            </p>
        </article>
    }
}
