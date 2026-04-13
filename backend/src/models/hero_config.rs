//! HeroConfig entity — maps to the `hero_config` table.
//!
//! Singleton table. Controls what visual elements appear in the hero section
//! (velocity ticker, ASCII art, pixel art) and typography overrides.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "hero_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub show_velocity: Option<bool>,
    pub show_ascii_donut: Option<bool>,
    pub show_ascii_wave: Option<bool>,
    pub show_pixel_art: Option<bool>,
    pub layout: Option<String>,
    pub accent_color: Option<String>,
    pub hero_name_size: Option<f64>,
    pub hero_name_weight: Option<f64>,
    pub hero_name_letter_spacing: Option<f64>,
    pub hero_name_line_height: Option<f64>,
    pub hero_name_text_wrap: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
