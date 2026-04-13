//! `/gifts` — Gift ideas and wishlists.

use leptos::*;
use leptos_meta::Title;

/// Gift guide and wishlist page.
#[component]
pub fn Gifts() -> impl IntoView {
    view! {
        <Title text="Gifts — Stüssy Senik"/>
        <section class="page page-gifts">
            <h1>"Gifts"</h1>
            <p>"A wishlist and gift ideas for collaborators and friends."</p>
            <a href="/">"← Home"</a>
        </section>
    }
}
