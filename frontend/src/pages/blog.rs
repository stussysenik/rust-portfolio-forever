//! `/blog` — Writing index.

use leptos::*;
use leptos_meta::Title;

/// Index of published articles and long-form writing.
#[component]
pub fn Blog() -> impl IntoView {
    view! {
        <Title text="Blog — Stüssy Senik"/>
        <section class="page page-blog">
            <h1>"Blog"</h1>
            <p>"Long-form writing on design, technology, and creative practice."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
