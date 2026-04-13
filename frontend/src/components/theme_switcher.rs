//! `ThemeSwitcher` — `<select>` that drives the global Theme signal.
//!
//! Leptos pattern: `use_context::<RwSignal<Theme>>()` retrieves the signal
//! injected in `App`.  `on:change` handler calls `.set()` to push a new value,
//! which triggers reactive re-renders anywhere the signal is read.

use leptos::*;

use crate::app::Theme;

/// Dropdown that switches the active visual theme.
#[component]
pub fn ThemeSwitcher() -> impl IntoView {
    // Retrieve the global theme signal from context.
    let theme = use_context::<RwSignal<Theme>>()
        .expect("ThemeSwitcher: Theme signal not found in context");

    let on_change = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        let next = match value.as_str() {
            "studio"     => Theme::Studio,
            "darkroom"   => Theme::Darkroom,
            "accessible" => Theme::Accessible,
            _            => Theme::Minimal,
        };
        theme.set(next);
    };

    view! {
        <label class="switcher-label">
            "Theme "
            <select
                class="theme-select"
                aria-label="Select visual theme"
                on:change=on_change
                prop:value=move || theme.get().as_str()
            >
                {Theme::all().iter().map(|t| {
                    let val = t.as_str();
                    view! { <option value=val>{val}</option> }
                }).collect::<Vec<_>>()}
            </select>
        </label>
    }
}
