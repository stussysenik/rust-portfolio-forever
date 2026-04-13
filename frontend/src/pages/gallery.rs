//! `/gallery` — Visual media gallery.

use leptos::*;
use leptos_meta::Title;

/// Photo and video gallery of work and personal projects.
#[component]
pub fn Gallery() -> impl IntoView {
    view! {
        <Title text="Gallery — Stüssy Senik"/>
        <section class="page page-gallery">
            <h1>"Gallery"</h1>
            <p>"Photography, video, and visual work — placeholder grid."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
