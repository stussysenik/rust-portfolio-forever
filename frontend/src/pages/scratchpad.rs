//! `/scratchpad` — Notes and rough ideas.

use leptos::*;
use leptos_meta::Title;

/// Public scratchpad — raw notes, half-baked ideas, and thinking-in-public.
#[component]
pub fn Scratchpad() -> impl IntoView {
    view! {
        <Title text="Scratchpad — Stüssy Senik"/>
        <section class="page page-scratchpad">
            <h1>"Scratchpad"</h1>
            <p>"Raw notes, half-baked ideas, and thinking out loud."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
