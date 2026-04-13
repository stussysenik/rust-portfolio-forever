//! `/works` — Selected projects.

use leptos::*;
use leptos_meta::Title;

/// Showcase of design and engineering projects.
#[component]
pub fn Works() -> impl IntoView {
    view! {
        <Title text="Work — Stüssy Senik"/>
        <section class="page page-works">
            <h1>"Work"</h1>
            <p>"Selected projects across AI/ML, computer graphics, and interactive systems."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
