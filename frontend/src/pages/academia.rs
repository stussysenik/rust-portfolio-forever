//! `/academia` — Academic research and publications.

use leptos::*;
use leptos_meta::Title;

/// Research papers, academic collaborations, and publications.
#[component]
pub fn Academia() -> impl IntoView {
    view! {
        <Title text="Academia — Stüssy Senik"/>
        <section class="page page-academia">
            <h1>"Academia"</h1>
            <p>"Research papers, publications, and academic collaborations."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
