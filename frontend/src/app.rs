//! Root `App` component.
//!
//! Responsibilities:
//!   1. Provide `leptos_meta` context for `<Title>` / `<Meta>` tags.
//!   2. Hold global reactive signals for Theme and Typeface.
//!   3. Synchronise those signals to `<html data-theme=… data-font=…>`.
//!   4. Wire the `Router` with all 18 routes.

use leptos::*;
use leptos_meta::*;
use leptos_router::*;

use crate::components::layout::Layout;
use crate::pages::{
    academia::Academia, admin::Admin, blog::Blog, blog_post::BlogPost, cv::Cv, gallery::Gallery,
    gifts::Gifts, home::Home, labs::Labs, likes::Likes, minor::Minor, not_found::NotFound,
    os::Os, process::Process, scratchpad::Scratchpad, talks::Talks, terminal::Terminal,
    works::Works,
};

// ---------------------------------------------------------------------------
// Theme
// ---------------------------------------------------------------------------

/// Visual theme variants applied via `data-theme` on `<html>`.
///
/// CSS can pick these up with `[data-theme="darkroom"] { … }`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    Minimal,
    Studio,
    Darkroom,
    Accessible,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Minimal => "minimal",
            Theme::Studio => "studio",
            Theme::Darkroom => "darkroom",
            Theme::Accessible => "accessible",
        }
    }

    pub fn all() -> &'static [Theme] {
        &[Theme::Minimal, Theme::Studio, Theme::Darkroom, Theme::Accessible]
    }
}

// ---------------------------------------------------------------------------
// Typeface
// ---------------------------------------------------------------------------

/// Font family variants applied via `data-font` on `<html>`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Typeface {
    Inter,
    JetBrainsMono,
    CrimsonPro,
    FiraCode,
    SpaceGrotesk,
}

impl Typeface {
    pub fn as_str(self) -> &'static str {
        match self {
            Typeface::Inter => "inter",
            Typeface::JetBrainsMono => "jetbrains-mono",
            Typeface::CrimsonPro => "crimson-pro",
            Typeface::FiraCode => "fira-code",
            Typeface::SpaceGrotesk => "space-grotesk",
        }
    }

    pub fn all() -> &'static [Typeface] {
        &[
            Typeface::Inter,
            Typeface::JetBrainsMono,
            Typeface::CrimsonPro,
            Typeface::FiraCode,
            Typeface::SpaceGrotesk,
        ]
    }
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

/// Root application component.
///
/// Leptos pattern: `provide_context` pushes values into a reactive context
/// tree so any descendant can call `use_context::<T>()` to read them without
/// prop drilling.
#[component]
pub fn App() -> impl IntoView {
    // Enable <Title>, <Meta>, <Link> components anywhere in the tree.
    provide_meta_context();

    // Global reactive theme + font signals.
    // `create_rw_signal` returns a single `RwSignal<T>` that combines a
    // read handle and a write handle — useful for context injection.
    let theme = create_rw_signal(Theme::Minimal);
    let typeface = create_rw_signal(Typeface::Inter);

    // Make them available to child components (theme/font switchers).
    provide_context(theme);
    provide_context(typeface);

    // Derive the `data-theme` / `data-font` attribute strings reactively.
    let theme_attr = move || theme.get().as_str();
    let font_attr = move || typeface.get().as_str();

    view! {
        // Inject a default page title; individual pages override it.
        <Title text="Stüssy Senik — Portfolio"/>

        // Apply theme + font to the <html> element via `attr:` bindings.
        // Leptos keeps these in sync whenever the signals change.
        <Html
            attr:data-theme=theme_attr
            attr:data-font=font_attr
        />

        <Router>
            // Layout wraps every route — nav, <main>, footer live here.
            <Layout>
                <Routes>
                    <Route path="/"          view=Home/>
                    <Route path="/works"     view=Works/>
                    <Route path="/talks"     view=Talks/>
                    <Route path="/likes"     view=Likes/>
                    <Route path="/blog"      view=Blog/>
                    // :slug is a dynamic segment — BlogPost reads it via use_params_map().
                    <Route path="/blog/:slug" view=BlogPost/>
                    <Route path="/gifts"     view=Gifts/>
                    <Route path="/cv"        view=Cv/>
                    <Route path="/terminal"  view=Terminal/>
                    <Route path="/process"   view=Process/>
                    <Route path="/gallery"   view=Gallery/>
                    <Route path="/labs"      view=Labs/>
                    <Route path="/os"        view=Os/>
                    <Route path="/minor"     view=Minor/>
                    <Route path="/scratchpad" view=Scratchpad/>
                    <Route path="/academia"  view=Academia/>
                    <Route path="/admin"     view=Admin/>
                    // Catch-all — must be last.
                    <Route path="/*any"      view=NotFound/>
                </Routes>
            </Layout>
        </Router>
    }
}
