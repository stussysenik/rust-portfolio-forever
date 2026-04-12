//! UI Components

use leptos::*;
use leptos_router::*;

/// Site header with navigation
#[component]
pub fn Header() -> impl IntoView {
    let (mobile_menu_open, set_mobile_menu_open) = create_signal(false);
    
    view! {
        <header class="site-header" role="banner">
            <div class="header-container">
                <a href="/" class="logo" aria-label="Home">
                    "Stüssy Senik"
                </a>
                
                <button 
                    class="mobile-menu-toggle"
                    aria-expanded=move || mobile_menu_open.get()
                    aria-controls="main-nav"
                    on:click=move |_| set_mobile_menu_open.update(|v| *v = !*v)
                >
                    <span class="sr-only">"Menu"</span>
                    <span aria-hidden="true">{move || if mobile_menu_open.get() { "✕" } else { "☰" }}</span>
                </button>
                
                <nav 
                    id="main-nav"
                    class=move || if mobile_menu_open.get() { "nav-open" } else { "" }
                    aria-label="Main navigation"
                >
                    <ul class="nav-list">
                        <NavItem href="/" label="Home"/>
                        <NavItem href="/works" label="Work"/>
                        <NavItem href="/cv" label="CV"/>
                        <NavItem href="/academia" label="Academia"/>
                        <NavItem href="/talks" label="Talks"/>
                        <NavItem href="/labs" label="Labs"/>
                        <NavItem href="/blog" label="Blog"/>
                    </ul>
                </nav>
            </div>
        </header>
    }
}

#[component]
fn NavItem(
    #[prop(into)] href: String,
    #[prop(into)] label: String,
) -> impl IntoView {
    let location = use_location();
    let is_active = move || location.pathname.get() == href;
    
    view! {
        <li class="nav-item">
            <A 
                href=href.clone()
                class=move || if is_active() { "nav-link active" } else { "nav-link" }
                aria-current=move || if is_active() { Some("page") } else { None }
            >
                {label}
            </A>
        </li>
    }
}

/// Site footer
#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="site-footer" role="contentinfo">
            <div class="footer-container">
                <div class="footer-section">
                    <h2 class="footer-heading">"Connect"</h2>
                    <ul class="social-links">
                        <li><a href="https://github.com" aria-label="GitHub">"GitHub"</a></li>
                        <li><a href="https://twitter.com" aria-label="Twitter">"Twitter"</a></li>
                        <li><a href="https://linkedin.com" aria-label="LinkedIn">"LinkedIn"</a></li>
                        <li><a href="mailto:hello@stussysenik.com" aria-label="Email">"Email"</a></li>
                    </ul>
                </div>
                
                <div class="footer-section">
                    <h2 class="footer-heading">"Colophon"</h2>
                    <p>"Built with Rust, Leptos, and WebAssembly"</p>
                </div>
                
                <div class="footer-bottom">
                    <p>"© 2024 Stüssy Senik. All rights reserved."</p>
                    <p class="accessibility-statement">
                        "Committed to accessibility (WCAG 2.2 AA)"
                    </p>
                </div>
            </div>
        </footer>
    }
}
