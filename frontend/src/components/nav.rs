//! `Nav` — primary navigation with links to every route.
//!
//! Leptos pattern: `<A href=…>` from `leptos_router` is a client-side link
//! that updates the URL via the History API without a full page reload.
//! It also sets `aria-current="page"` on the active link automatically.

use leptos::*;
use leptos_router::A;

/// Full route link list rendered as a `<nav>`.
#[component]
pub fn Nav() -> impl IntoView {
    view! {
        <nav class="site-nav" aria-label="Main navigation">
            <ul class="nav-list">
                <li><A href="/"           exact=true>"Home"</A></li>
                <li><A href="/works"      >"Work"</A></li>
                <li><A href="/talks"      >"Talks"</A></li>
                <li><A href="/likes"      >"Likes"</A></li>
                <li><A href="/blog"       >"Blog"</A></li>
                <li><A href="/gifts"      >"Gifts"</A></li>
                <li><A href="/cv"         >"CV"</A></li>
                <li><A href="/terminal"   >"Terminal"</A></li>
                <li><A href="/process"    >"Process"</A></li>
                <li><A href="/gallery"    >"Gallery"</A></li>
                <li><A href="/labs"       >"Labs"</A></li>
                <li><A href="/os"         >"OS"</A></li>
                <li><A href="/minor"      >"Minor"</A></li>
                <li><A href="/scratchpad" >"Scratchpad"</A></li>
                <li><A href="/academia"   >"Academia"</A></li>
                <li><A href="/admin"      >"Admin"</A></li>
            </ul>
        </nav>
    }
}
