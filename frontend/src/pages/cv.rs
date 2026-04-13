//! `/cv` — Curriculum vitae.

use leptos::*;
use leptos_meta::Title;

/// Full professional CV / résumé.
#[component]
pub fn Cv() -> impl IntoView {
    view! {
        <Title text="CV — Stüssy Senik"/>
        <section class="page page-cv">
            <h1>"Curriculum Vitae"</h1>
            <p>"Experience, education, and technical skills — placeholder."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
