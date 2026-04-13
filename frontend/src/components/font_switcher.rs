//! `FontSwitcher` — `<select>` that drives the global Typeface signal.
//!
//! Same pattern as `ThemeSwitcher`: retrieves a context signal, writes on
//! `on:change`.  CSS listens to `[data-font="…"]` on `<html>` to swap fonts.

use leptos::*;

use crate::app::Typeface;

/// Dropdown that switches the active typeface.
#[component]
pub fn FontSwitcher() -> impl IntoView {
    let typeface = use_context::<RwSignal<Typeface>>()
        .expect("FontSwitcher: Typeface signal not found in context");

    let on_change = move |ev: leptos::ev::Event| {
        let value = event_target_value(&ev);
        let next = match value.as_str() {
            "jetbrains-mono" => Typeface::JetBrainsMono,
            "crimson-pro"    => Typeface::CrimsonPro,
            "fira-code"      => Typeface::FiraCode,
            "space-grotesk"  => Typeface::SpaceGrotesk,
            _                => Typeface::Inter,
        };
        typeface.set(next);
    };

    view! {
        <label class="switcher-label">
            "Font "
            <select
                class="font-select"
                aria-label="Select typeface"
                on:change=on_change
                prop:value=move || typeface.get().as_str()
            >
                {Typeface::all().iter().map(|t| {
                    let val = t.as_str();
                    view! { <option value=val>{val}</option> }
                }).collect::<Vec<_>>()}
            </select>
        </label>
    }
}
