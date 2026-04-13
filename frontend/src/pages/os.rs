//! `/os` — Open source contributions and projects.

use leptos::*;
use leptos_meta::Title;

/// Open source work, contributions, and published crates / packages.
#[component]
pub fn Os() -> impl IntoView {
    view! {
        <Title text="Open Source — Stüssy Senik"/>
        <section class="page page-os">
            <h1>"Open Source"</h1>
            <p>"Contributions, published crates, and community projects."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
