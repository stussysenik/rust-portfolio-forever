//! `/*any` — 404 catch-all page.
//!
//! Leptos pattern: place this route last inside `<Routes>` using `path="/*any"`.
//! The `*any` wildcard matches any URL not matched by earlier routes.

use leptos::*;
use leptos_meta::Title;

/// Displayed for any URL that doesn't match a defined route.
#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <Title text="404 — Stüssy Senik"/>
        <section class="page page-not-found">
            <h1>"404 — Not Found"</h1>
            <p>"That page doesn't exist. Check the URL or head back home."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
