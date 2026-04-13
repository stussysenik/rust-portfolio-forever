//! `/talks` — Speaking engagements and workshops.

use leptos::*;
use leptos_meta::Title;

/// Conferences, keynotes, and workshop appearances.
#[component]
pub fn Talks() -> impl IntoView {
    view! {
        <Title text="Talks — Stüssy Senik"/>
        <section class="page page-talks">
            <h1>"Talks"</h1>
            <p>"Conferences, keynotes, and workshop appearances."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
