//! Animation System
//! Dual-engine with GPU acceleration

use leptos::*;
use wasm_bindgen::prelude::*;
use web_sys::{window, HtmlElement};

#[derive(Clone, Copy, PartialEq)]
pub enum AnimationEngine {
    AnimeJS,
    GSAP,
}

impl AnimationEngine {
    pub fn as_str(&self) -> &'static str {
        match self {
            AnimationEngine::AnimeJS => "animejs",
            AnimationEngine::GSAP => "gsap",
        }
    }
}

pub struct AnimationController {
    engine: AnimationEngine,
    reduced_motion: bool,
}

impl AnimationController {
    pub fn new() -> Self {
        Self {
            engine: AnimationEngine::AnimeJS,
            reduced_motion: check_reduced_motion(),
        }
    }
    
    pub fn set_engine(&mut self, engine: AnimationEngine) {
        self.engine = engine;
    }
}

fn check_reduced_motion() -> bool {
    window()
        .and_then(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}
