//! `/labs` — Experimental prototypes and playground.

use leptos::*;
use leptos_meta::Title;

/// Experimental prototypes and technology explorations.
#[component]
pub fn Labs() -> impl IntoView {
    view! {
        <Title text="Labs — Stüssy Senik"/>
        <section class="page page-labs">
            <h1>"Labs"</h1>
            <p>"Experimental prototypes — WebGPU, WASM, ML, and more."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
