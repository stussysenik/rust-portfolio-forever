//! `/process` — Design and engineering process documentation.

use leptos::*;
use leptos_meta::Title;

/// How I approach design and engineering challenges.
#[component]
pub fn Process() -> impl IntoView {
    view! {
        <Title text="Process — Stüssy Senik"/>
        <section class="page page-process">
            <h1>"Process"</h1>
            <p>"How I approach design and engineering challenges from brief to delivery."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
