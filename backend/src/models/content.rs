//! Content Models
//! 
//! Database models for portfolio content with full type safety

use chrono::{DateTime, Utc};
use sea_orm::entity::prelude::*;
use sea_orm::{Set, Unchanged, QueryOrder, QuerySelect, DeleteResult};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Content item entity
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "content")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub section: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub media: Json, // Vec<MediaItem>
    pub metadata: Json, // ContentMetadata
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published: bool,
    pub order: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}

/// Media item (image, video, audio, document)
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MediaItem {
    pub id: String,
    pub media_type: MediaType,
    pub url: String,
    pub thumbnail_url: Option<String>,
    /// Alt text for accessibility (required for images)
    pub alt_text: Option<String>,
    pub aspect_ratio: Option<f32>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub caption: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum MediaType {
    Image,
    Video,
    Audio,
    Document,
}

/// Content metadata
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ContentMetadata {
    pub tools: Vec<String>,
    pub technologies: Vec<String>,
    pub categories: Vec<String>,
    pub year: Option<i32>,
    pub client: Option<String>,
    pub role: Option<String>,
    pub links: Vec<Link>,
    pub github_url: Option<String>,
    pub demo_url: Option<String>,
    pub awards: Vec<String>,
    pub press: Vec<PressMention>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PressMention {
    pub publication: String,
    pub title: String,
    pub url: String,
    pub date: DateTime<Utc>,
}

/// Content operations
pub struct Content;

impl Content {
    /// Find content by ID
    pub async fn find_by_id(db: &DatabaseConnection, id: Uuid) -> Result<Option<Model>, DbErr> {
        Entity::find_by_id(id).one(db).await
    }
    
    /// Find content with filters
    pub async fn find_filtered(
        db: &DatabaseConnection,
        filter: &crate::controllers::content::ContentFilter,
        offset: i64,
        limit: i64,
    ) -> Result<(Vec<Model>, u64), DbErr> {
        let mut query = Entity::find();
        
        // Apply filters
        if let Some(ref section) = filter.section {
            query = query.filter(Column::Section.eq(section.clone()));
        }
        
        if let Some(published) = filter.published {
            query = query.filter(Column::Published.eq(published));
        }
        
        // Get total count
        let total = query.clone().count(db).await?;
        
        // Apply pagination and ordering
        let items = query
            .order_by_asc(Column::Order)
            .order_by_desc(Column::CreatedAt)
            .offset(offset as u64)
            .limit(limit as u64)
            .all(db)
            .await?;
        
        Ok((items, total))
    }
    
    /// Create new content
    pub async fn create(db: &DatabaseConnection, item: &ContentItem) -> Result<Model, DbErr> {
        let active_model = ActiveModel {
            id: Set(item.id),
            section: Set(item.section.clone()),
            title: Set(item.title.clone()),
            description: Set(item.description.clone()),
            content: Set(item.content.clone()),
            media: Set(serde_json::to_value(&item.media).unwrap_or_default()),
            metadata: Set(serde_json::to_value(&item.metadata).unwrap_or_default()),
            created_at: Set(item.created_at),
            updated_at: Set(item.updated_at),
            published: Set(item.published),
            order: Set(item.order),
        };
        
        active_model.insert(db).await
    }
    
    /// Update content
    pub async fn update(db: &DatabaseConnection, item: &ContentItem) -> Result<Model, DbErr> {
        let active_model = ActiveModel {
            id: Set(item.id),
            section: Set(item.section.clone()),
            title: Set(item.title.clone()),
            description: Set(item.description.clone()),
            content: Set(item.content.clone()),
            media: Set(serde_json::to_value(&item.media).unwrap_or_default()),
            metadata: Set(serde_json::to_value(&item.metadata).unwrap_or_default()),
            created_at: Unchanged(item.created_at),
            updated_at: Set(item.updated_at),
            published: Set(item.published),
            order: Set(item.order),
        };
        
        active_model.update(db).await
    }
    
    /// Delete content
    pub async fn delete(db: &DatabaseConnection, id: Uuid) -> Result<DeleteResult, DbErr> {
        Entity::delete_by_id(id).exec(db).await
    }
}

/// Content item (API representation)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContentItem {
    pub id: Uuid,
    pub section: String,
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub media: Vec<MediaItem>,
    pub metadata: ContentMetadata,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub published: bool,
    pub order: i32,
}

impl From<Model> for ContentItem {
    fn from(model: Model) -> Self {
        Self {
            id: model.id,
            section: model.section,
            title: model.title,
            description: model.description,
            content: model.content,
            media: serde_json::from_value(model.media).unwrap_or_default(),
            metadata: serde_json::from_value(model.metadata).unwrap_or_default(),
            created_at: model.created_at,
            updated_at: model.updated_at,
            published: model.published,
            order: model.order,
        }
    }
}
