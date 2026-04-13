//! `/minor` — Minor works and side projects.

use leptos::*;
use leptos_meta::Title;

/// Smaller projects and explorations that didn't make the main portfolio.
#[component]
pub fn Minor() -> impl IntoView {
    view! {
        <Title text="Minor — Stüssy Senik"/>
        <section class="page page-minor">
            <h1>"Minor"</h1>
            <p>"Smaller explorations, side projects, and work-in-progress pieces."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
