//! `Layout` — the persistent shell that wraps every page.
//!
//! Leptos pattern: the `children` prop accepts a `Children` function
//! (a `Box<dyn Fn() -> Fragment>`) that the component calls to render
//! whatever the router placed inside `<Layout>…</Layout>`.

use leptos::*;

use crate::components::nav::Nav;
use crate::components::theme_switcher::ThemeSwitcher;
use crate::components::font_switcher::FontSwitcher;

/// Outer shell: `<nav>` + `<main>` + `<footer>`.
///
/// The router's `<Routes>` outlet is rendered as `children` here.
#[component]
pub fn Layout(children: Children) -> impl IntoView {
    view! {
        <div class="app-shell">
            <header class="site-header" role="banner">
                <a href="/" class="site-logo" aria-label="Home">
                    "Stüssy Senik"
                </a>
                <Nav/>
                <div class="header-controls">
                    <ThemeSwitcher/>
                    <FontSwitcher/>
                </div>
            </header>

            // Route content is injected here by calling the children closure.
            <main id="main-content" class="site-main" role="main" tabindex="-1">
                {children()}
            </main>

            <footer class="site-footer" role="contentinfo">
                <p>"Built with Rust · Leptos · WebAssembly"</p>
                <p>
                    <a href="https://github.com" rel="noopener noreferrer">"GitHub"</a>
                    " · "
                    <a href="mailto:hello@stussysenik.com">"Email"</a>
                </p>
            </footer>
        </div>
    }
}
