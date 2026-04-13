//! `/blog/:slug` — Individual blog post.
//!
//! Leptos pattern: `use_params_map()` returns a reactive `Memo<ParamsMap>`
//! which re-evaluates whenever the URL changes.  Access `:slug` via `.get("slug")`.

use leptos::*;
use leptos_meta::Title;
use leptos_router::use_params_map;

/// Renders a single blog post identified by its URL slug.
#[component]
pub fn BlogPost() -> impl IntoView {
    // `use_params_map` gives reactive access to URL path parameters.
    let params = use_params_map();
    let slug = move || params.with(|p| p.get("slug").cloned().unwrap_or_default());

    view! {
        <Title text="Post — Stüssy Senik"/>
        <section class="page page-blog-post">
            <h1>"Blog Post: " {slug}</h1>
            <p>"Placeholder — content will load from the backend API once ready."</p>
            <a href="/blog">"← Blog"</a>
        </section>
    }
}
