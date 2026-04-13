//! GitHub project routes — CRUD for the `github_project` table.
//!
//! Supports lookup by UUID or by the unique `repo_name` string.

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
use crate::models::github_project::{
    ActiveModel as GithubProjectActiveModel, Column as GithubProjectColumn,
    Entity as GithubProject, Model as GithubProjectModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/github", get(list).post(create))
        .route(
            "/api/v1/github/:repo_name",
            get(get_by_repo).patch(update).delete(remove),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<GithubProjectModel>>> {
    let db = db_ref(&state)?;
    let rows = GithubProject::find()
        .filter(GithubProjectColumn::Enabled.eq(true))
        .order_by_asc(GithubProjectColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_by_repo(
    State(state): State<AppState>,
    Path(repo_name): Path<String>,
) -> Result<Json<GithubProjectModel>> {
    let db = db_ref(&state)?;
    let row = GithubProject::find()
        .filter(GithubProjectColumn::RepoName.eq(repo_name.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("github project {repo_name}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<GithubProjectModel>)> {
    let db = db_ref(&state)?;
    let mut model: GithubProjectModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: GithubProjectActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(repo_name): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<GithubProjectModel>> {
    let db = db_ref(&state)?;
    let existing = GithubProject::find()
        .filter(GithubProjectColumn::RepoName.eq(repo_name.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("github project {repo_name}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: GithubProjectModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: GithubProjectActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(repo_name): Path<String>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let existing = GithubProject::find()
        .filter(GithubProjectColumn::RepoName.eq(repo_name.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("github project {repo_name}")))?;
    let _ = GithubProject::delete_by_id(existing.id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}
