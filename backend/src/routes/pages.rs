//! Pages routes — CRUD for the `page` table.
//!
//! Two list variants:
//! - `/api/v1/pages`     — all pages (admin)
//! - `/api/v1/pages/nav` — only navigation-visible pages, ordered by nav_order

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder,
};
use uuid::Uuid;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::page::{
    ActiveModel as PageActiveModel, Column as PageColumn, Entity as Page, Model as PageModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/pages", get(list).post(create))
        .route("/api/v1/pages/nav", get(list_nav))
        .route(
            "/api/v1/pages/:id",
            get(get_one).patch(update).delete(remove),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<PageModel>>> {
    let db = db_ref(&state)?;
    let rows = Page::find()
        .order_by_asc(PageColumn::NavOrder)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn list_nav(State(state): State<AppState>) -> Result<Json<Vec<PageModel>>> {
    let db = db_ref(&state)?;
    let rows = Page::find()
        .filter(PageColumn::NavVisible.eq(true))
        .filter(PageColumn::Visible.eq(true))
        .order_by_asc(PageColumn::NavOrder)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<PageModel>> {
    let db = db_ref(&state)?;
    let row = Page::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("page {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<PageModel>)> {
    let db = db_ref(&state)?;
    let mut model: PageModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: PageActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<PageModel>> {
    let db = db_ref(&state)?;
    let existing = Page::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("page {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: PageModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: PageActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = Page::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("page {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}
