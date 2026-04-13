//! Admin history routes — read-only audit log.
//!
//! Accepts `table`, `field`, `page`, and `per_page` query params.

use axum::{
    extract::{Query, State},
    routing::get,
    Json, Router,
};
use sea_orm::{
    ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};

use portfolio_shared::api::AdminHistoryQuery;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::admin_history::{
    Column as AdminHistoryColumn, Entity as AdminHistory, Model as AdminHistoryModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/api/v1/admin-history", get(list))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<AdminHistoryQuery>,
) -> Result<Json<Vec<AdminHistoryModel>>> {
    let db = db_ref(&state)?;
    let mut q = AdminHistory::find().order_by_desc(AdminHistoryColumn::Timestamp);
    if let Some(table) = query.table {
        q = q.filter(AdminHistoryColumn::Table.eq(table));
    }
    if let Some(field) = query.field {
        q = q.filter(AdminHistoryColumn::Field.eq(field));
    }
    let per_page = query.per_page.unwrap_or(50).clamp(1, 200) as u64;
    let page = query.page.unwrap_or(1).max(1) as u64;
    let paginator = q.paginate(db, per_page);
    let rows = paginator
        .fetch_page(page - 1)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}
