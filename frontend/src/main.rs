//! Portfolio Frontend - Leptos WASM Application
//! 
//! WASM-first portfolio showcasing:
//! - Leptos reactive framework
//! - Dual animation engine (Anime.js/GSAP)
//! - GPU-accelerated shaders
//! - Real-time collaboration
//! - Full accessibility (GOV.UK, WCAG 2.2)

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

mod components;
mod pages;
mod animation;
mod websocket;
mod accessibility;

use components::*;
use pages::*;

fn main() {
    // Initialize WASM logger
    wasm_logger::init(wasm_logger::Config::default());
    
    // Mount the application
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

/// Main application component
#[component]
fn App() -> impl IntoView {
    // Provide meta context for SEO
    provide_meta_context();
    
    // Animation engine signal
    let (animation_engine, set_animation_engine) = create_signal("animejs".to_string());
    provide_context(animation_engine);
    provide_context(set_animation_engine);
    
    // WebSocket connection for real-time updates
    let ws = websocket::RealtimeSocket::new("ws://localhost:3000/ws");
    provide_context(ws);
    
    // Reduced motion preference
    let prefers_reduced_motion = accessibility::use_reduced_motion();
    provide_context(prefers_reduced_motion);
    
    view! {
        <Title formatter=|text| format!("{} | Stüssy Senik", text)/>
        
        <Router>
            <SkipLink/>
            
            <div class="app">
                <Header/>
                
                <main id="main-content" role="main" tabindex="-1">
                    <Routes>
                        <Route path="/" view=HomePage/>
                        <Route path="/works" view=WorksPage/>
                        <Route path="/cv" view=CvPage/>
                        <Route path="/academia" view=AcademiaPage/>
                        <Route path="/talks" view=TalksPage/>
                        <Route path="/labs" view=LabsPage/>
                        <Route path="/process" view=ProcessPage/>
                        <Route path="/blog" view=BlogPage/>
                        <Route path="/admin" view=AdminPage/>
                        <Route path="/*any" view=NotFound/>
                    </Routes>
                </main>
                
                <Footer/>
                
                <LiveRegion/>
                <CollaborationCursors/>
            </div>
        </Router>
    }
}

/// Skip to main content link (accessibility)
#[component]
fn SkipLink() -> impl IntoView {
    view! {
        <a
            href="#main-content"
            class="skip-link"
        >
            "Skip to main content"
        </a>
    }
}

/// Live region for screen reader announcements
#[component]
fn LiveRegion() -> impl IntoView {
    let (announcements, set_announcements) = create_signal(Vec::new());
    provide_context(set_announcements);
    
    view! {
        <div
            class="visually-hidden"
            role="status"
            aria-live="polite"
            aria-atomic="true"
        >
            {move || announcements.get().last().cloned().unwrap_or_default()}
        </div>
        <div
            class="visually-hidden"
            role="alert"
            aria-live="assertive"
            aria-atomic="true"
        >
            // Alert announcements
        </div>
    }
}

/// Collaboration cursors for real-time editing
#[component]
fn CollaborationCursors() -> impl IntoView {
    // Track other users' cursor positions
    let (cursors, _set_cursors) = create_signal(Vec::<CursorPosition>::new());
    
    view! {
        <div class="collaboration-cursors" aria-hidden="true">
            <For
                each=cursors
                key=|cursor| cursor.user_id.clone()
                children=move |cursor| {
                    view! {
                        <div
                            class="cursor"
                            style=move || format!(
                                "transform: translate({}px, {}px);",
                                cursor.x, cursor.y
                            )
                        >
                            <div class="cursor-icon" style=format!("color: {}", cursor.color)>
                                <svg viewBox="0 0 24 24" width="24" height="24">
                                    <path d="M5.5 3.21V20.8c0 .45.54.67.85.35l4.86-4.86a.5.5 0 0 1 .35-.15h6.87a.5.5 0 0 0 .35-.85L6.35 2.85a.5.5 0 0 0-.85.35Z" fill="currentColor"/>
                                </svg>
                            </div>
                            <span class="cursor-label">{cursor.user_name}</span>
                        </div>
                    }
                }
            />
        </div>
    }
}

#[derive(Clone)]
struct CursorPosition {
    user_id: String,
    user_name: String,
    x: f64,
    y: f64,
    color: String,
}
