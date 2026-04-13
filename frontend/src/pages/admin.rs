//! `/admin` — Content management interface.

use leptos::*;
use leptos_meta::Title;

/// Admin dashboard for managing portfolio content.
///
/// TODO: Gate this route behind authentication once the backend auth layer lands.
#[component]
pub fn Admin() -> impl IntoView {
    view! {
        <Title text="Admin — Stüssy Senik"/>
        <section class="page page-admin">
            <h1>"Admin"</h1>
            <p>"Content management dashboard — authentication required in production."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
