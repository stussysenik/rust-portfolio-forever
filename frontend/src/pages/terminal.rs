//! `/terminal` — Interactive browser terminal.

use leptos::*;
use leptos_meta::Title;

/// An interactive terminal emulator running in the browser via WASM.
#[component]
pub fn Terminal() -> impl IntoView {
    view! {
        <Title text="Terminal — Stüssy Senik"/>
        <section class="page page-terminal">
            <h1>"Terminal"</h1>
            <p>"Interactive browser terminal — WASM-powered, coming soon."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
