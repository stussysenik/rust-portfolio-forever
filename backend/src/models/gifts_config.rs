//! GiftsConfig entity — maps to the `gifts_config` table.
//!
//! Singleton table storing the "gifts" / collaboration manifesto content — a
//! title, a long-form manifesto body, an optional call-to-action, and a
//! contact email.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "gifts_config")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub title: String,
    pub manifesto: String,
    pub call_to_action: Option<String>,
    pub contact_email: Option<String>,
    pub visible: bool,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
