//! Accessibility utilities

use leptos::*;
use web_sys::window;

/// Hook to detect reduced motion preference
pub fn use_reduced_motion() -> Signal<bool> {
    let (prefers, set_prefers) = create_signal(check_reduced_motion());
    
    create_effect(move |_| {
        if let Some(window) = window() {
            if let Ok(Some(media_query)) = window.match_media("(prefers-reduced-motion: reduce)") {
                let closure = Closure::wrap(Box::new(move |e: web_sys::MediaQueryListEvent| {
                    set_prefers.set(e.matches());
                }) as Box<dyn FnMut(_)>);
                
                let _ = media_query.add_listener_with_callback(closure.as_ref().unchecked_ref());
                closure.forget();
            }
        }
    });
    
    prefers.into()
}

fn check_reduced_motion() -> bool {
    window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

/// Focus trap for modals
pub fn use_focus_trap(container_ref: NodeRef<html::Div>) {
    // Implementation would trap focus within modal
}

/// Announce to screen readers
pub fn announce(message: &str, priority: &str) {
    // Would update live region
    let _ = message;
    let _ = priority;
}
