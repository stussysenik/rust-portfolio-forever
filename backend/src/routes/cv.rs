//! CV routes — profile singleton + entries + languages.
//!
//! Sub-resources:
//! - `/api/v1/cv`                — composite bundle (profile + entries + languages)
//! - `/api/v1/cv/profile`        — singleton CvProfile
//! - `/api/v1/cv/entries`        — list of CvEntry (work, education, awards…)
//! - `/api/v1/cv/entries/:id`    — individual CvEntry CRUD
//! - `/api/v1/cv/languages`      — spoken language proficiency entries

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use portfolio_shared::api::{CvEntryCreate, CvEntryUpdate};

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::cv_entry::{
    ActiveModel as CvEntryActiveModel, Column as CvEntryColumn, Entity as CvEntry,
    Model as CvEntryModel,
};
use crate::models::cv_language::{
    Column as CvLanguageColumn, Entity as CvLanguage, Model as CvLanguageModel,
};
use crate::models::cv_profile::{
    ActiveModel as CvProfileActiveModel, Entity as CvProfile, Model as CvProfileModel,
};
use crate::models::cv_section::{
    Column as CvSectionColumn, Entity as CvSection, Model as CvSectionModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/cv", get(get_visible_cv))
        .route(
            "/api/v1/cv/profile",
            get(get_profile).put(replace_profile).patch(patch_profile),
        )
        .route("/api/v1/cv/entries", get(list_entries).post(create_entry))
        .route(
            "/api/v1/cv/entries/:id",
            get(get_entry).patch(update_entry).delete(delete_entry),
        )
        .route("/api/v1/cv/languages", get(list_languages))
        .route("/api/v1/cv/sections", get(list_sections))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

#[derive(Debug, Clone, Deserialize, Default)]
struct EntryListQuery {
    pub entry_type: Option<String>,
}

/// Composite response matching the legacy `getVisibleCV` Convex bundle.
#[derive(Debug, Clone, Serialize)]
struct CvBundle {
    profile: Option<CvProfileModel>,
    entries: Vec<CvEntryModel>,
    languages: Vec<CvLanguageModel>,
    sections: Vec<CvSectionModel>,
}

async fn get_visible_cv(State(state): State<AppState>) -> Result<Json<CvBundle>> {
    let db = db_ref(&state)?;
    let profile = CvProfile::find().one(db).await.map_err(AppError::from)?;
    let entries = CvEntry::find()
        .filter(CvEntryColumn::Visible.eq(true))
        .order_by_asc(CvEntryColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    let languages = CvLanguage::find()
        .filter(CvLanguageColumn::Visible.eq(true))
        .order_by_asc(CvLanguageColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    let sections = CvSection::find()
        .filter(CvSectionColumn::Visible.eq(true))
        .order_by_asc(CvSectionColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(CvBundle {
        profile,
        entries,
        languages,
        sections,
    }))
}

// ── CvProfile (singleton) ─────────────────────────────────────────────────

async fn get_profile(State(state): State<AppState>) -> Result<Json<CvProfileModel>> {
    let db = db_ref(&state)?;
    let row = CvProfile::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("cv profile".to_string()))?;
    Ok(Json(row))
}

async fn replace_profile(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<CvProfileModel>> {
    // For a singleton we upsert — delete existing + insert, but to avoid losing
    // the id we just deserialise into an ActiveModel.
    let db = db_ref(&state)?;
    let existing = CvProfile::find().one(db).await.map_err(AppError::from)?;
    let mut model: CvProfileModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    if let Some(existing) = existing {
        model.id = existing.id;
        let active: CvProfileActiveModel = model.clone().into();
        let updated = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(updated))
    } else {
        model.id = Uuid::new_v4();
        let active: CvProfileActiveModel = model.into();
        let inserted = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(inserted))
    }
}

async fn patch_profile(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<CvProfileModel>> {
    let db = db_ref(&state)?;
    let existing = CvProfile::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("cv profile".to_string()))?;
    // Merge json: serialise existing, merge payload, deserialise back
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: CvProfileModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: CvProfileActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

// ── CvEntries ─────────────────────────────────────────────────────────────

async fn list_entries(
    State(state): State<AppState>,
    Query(query): Query<EntryListQuery>,
) -> Result<Json<Vec<CvEntryModel>>> {
    let db = db_ref(&state)?;
    let mut q = CvEntry::find().order_by_asc(CvEntryColumn::Order);
    if let Some(et) = query.entry_type {
        q = q.filter(CvEntryColumn::EntryType.eq(et));
    }
    let rows = q.all(db).await.map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_entry(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<CvEntryModel>> {
    let db = db_ref(&state)?;
    let row = CvEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("cv entry {id}")))?;
    Ok(Json(row))
}

async fn create_entry(
    State(state): State<AppState>,
    Json(payload): Json<CvEntryCreate>,
) -> Result<(StatusCode, Json<CvEntryModel>)> {
    let db = db_ref(&state)?;
    let entry_type = serde_json::to_value(&payload.entry_type)
        .map_err(|e| AppError::BadRequest(e.to_string()))?
        .as_str()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "work".to_string());
    let active = CvEntryActiveModel {
        id: Set(Uuid::new_v4()),
        entry_type: Set(entry_type),
        title: Set(payload.title),
        organization: Set(payload.organization),
        location: Set(payload.location),
        start_date: Set(payload.start_date),
        end_date: Set(payload.end_date),
        description: Set(payload.description),
        highlights: Set(serde_json::to_value(payload.highlights.unwrap_or_default())
            .unwrap_or(serde_json::json!([]))),
        tools: Set(serde_json::to_value(payload.tools.unwrap_or_default())
            .unwrap_or(serde_json::json!([]))),
        collaborators: Set(serde_json::to_value(payload.collaborators.unwrap_or_default())
            .unwrap_or(serde_json::json!([]))),
        url: Set(payload.url),
        order: Set(payload.order),
        visible: Set(payload.visible),
    };
    let model = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(model)))
}

async fn update_entry(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<CvEntryUpdate>,
) -> Result<Json<CvEntryModel>> {
    let db = db_ref(&state)?;
    let existing = CvEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("cv entry {id}")))?;
    let mut active: CvEntryActiveModel = existing.into();
    if let Some(v) = payload.title {
        active.title = Set(v);
    }
    if let Some(v) = payload.organization {
        active.organization = Set(Some(v));
    }
    if let Some(v) = payload.location {
        active.location = Set(Some(v));
    }
    if let Some(v) = payload.start_date {
        active.start_date = Set(v);
    }
    if let Some(v) = payload.end_date {
        active.end_date = Set(Some(v));
    }
    if let Some(v) = payload.description {
        active.description = Set(Some(v));
    }
    if let Some(v) = payload.highlights {
        active.highlights = Set(serde_json::to_value(v).unwrap_or(serde_json::json!([])));
    }
    if let Some(v) = payload.tools {
        active.tools = Set(serde_json::to_value(v).unwrap_or(serde_json::json!([])));
    }
    if let Some(v) = payload.url {
        active.url = Set(Some(v));
    }
    if let Some(v) = payload.order {
        active.order = Set(v);
    }
    if let Some(v) = payload.visible {
        active.visible = Set(v);
    }
    let model = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(model))
}

async fn delete_entry(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = CvEntry::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("cv entry {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── CvLanguages ───────────────────────────────────────────────────────────

async fn list_languages(
    State(state): State<AppState>,
) -> Result<Json<Vec<CvLanguageModel>>> {
    let db = db_ref(&state)?;
    let rows = CvLanguage::find()
        .filter(CvLanguageColumn::Visible.eq(true))
        .order_by_asc(CvLanguageColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

// ── CvSections ────────────────────────────────────────────────────────────

async fn list_sections(
    State(state): State<AppState>,
) -> Result<Json<Vec<CvSectionModel>>> {
    let db = db_ref(&state)?;
    let rows = CvSection::find()
        .filter(CvSectionColumn::Visible.eq(true))
        .order_by_asc(CvSectionColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}
