//! `/likes` — Curated links and recommendations.

use leptos::*;
use leptos_meta::Title;

/// A curated list of tools, articles, and things I enjoy.
#[component]
pub fn Likes() -> impl IntoView {
    view! {
        <Title text="Likes — Stüssy Senik"/>
        <section class="page page-likes">
            <h1>"Likes"</h1>
            <p>"A curated list of tools, articles, and things worth sharing."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
