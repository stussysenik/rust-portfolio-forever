//! Hero section routes.
//!
//! Two sub-resources:
//! - `/api/v1/hero-config`       — singleton HeroConfig document
//! - `/api/v1/hero/case-studies` — list of HeroCaseStudy cards

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;

use portfolio_shared::api::{HeroCaseStudyCreate, HeroCaseStudyUpdate, HeroConfigUpdate};

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::hero_case_study::{
    ActiveModel as HeroCaseStudyActiveModel, Column as HeroCaseStudyColumn,
    Entity as HeroCaseStudy, Model as HeroCaseStudyModel,
};
use crate::models::hero_config::{
    ActiveModel as HeroConfigActiveModel, Entity as HeroConfig, Model as HeroConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/hero-config",
            get(get_config).put(replace_config).patch(patch_config),
        )
        .route(
            "/api/v1/hero/case-studies",
            get(list_case_studies).post(create_case_study),
        )
        .route(
            "/api/v1/hero/case-studies/:id",
            get(get_case_study)
                .patch(update_case_study)
                .delete(delete_case_study),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

// ── HeroConfig (singleton) ────────────────────────────────────────────────

async fn get_config(State(state): State<AppState>) -> Result<Json<HeroConfigModel>> {
    let db = db_ref(&state)?;
    let row = HeroConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("hero config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<HeroConfigUpdate>,
) -> Result<Json<HeroConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<HeroConfigUpdate>,
) -> Result<Json<HeroConfigModel>> {
    let db = db_ref(&state)?;
    let existing = HeroConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut active: HeroConfigActiveModel = row.into();
        if let Some(v) = payload.show_velocity {
            active.show_velocity = Set(Some(v));
        }
        if let Some(v) = payload.show_ascii_donut {
            active.show_ascii_donut = Set(Some(v));
        }
        if let Some(v) = payload.show_ascii_wave {
            active.show_ascii_wave = Set(Some(v));
        }
        if let Some(v) = payload.show_pixel_art {
            active.show_pixel_art = Set(Some(v));
        }
        if let Some(v) = payload.layout {
            active.layout = Set(Some(v));
        }
        if let Some(v) = payload.accent_color {
            active.accent_color = Set(Some(v));
        }
        if let Some(v) = payload.hero_name_size {
            active.hero_name_size = Set(Some(v));
        }
        if let Some(v) = payload.hero_name_weight {
            active.hero_name_weight = Set(Some(v));
        }
        let model = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    } else {
        let active = HeroConfigActiveModel {
            id: Set(Uuid::new_v4()),
            show_velocity: Set(payload.show_velocity),
            show_ascii_donut: Set(payload.show_ascii_donut),
            show_ascii_wave: Set(payload.show_ascii_wave),
            show_pixel_art: Set(payload.show_pixel_art),
            layout: Set(payload.layout),
            accent_color: Set(payload.accent_color),
            hero_name_size: Set(payload.hero_name_size),
            hero_name_weight: Set(payload.hero_name_weight),
            hero_name_letter_spacing: Set(None),
            hero_name_line_height: Set(None),
            hero_name_text_wrap: Set(None),
        };
        let model = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    }
}

// ── HeroCaseStudies ───────────────────────────────────────────────────────

async fn list_case_studies(
    State(state): State<AppState>,
) -> Result<Json<Vec<HeroCaseStudyModel>>> {
    let db = db_ref(&state)?;
    let rows = HeroCaseStudy::find()
        .filter(HeroCaseStudyColumn::Visible.eq(true))
        .order_by_asc(HeroCaseStudyColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_case_study(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<HeroCaseStudyModel>> {
    let db = db_ref(&state)?;
    let row = HeroCaseStudy::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("hero case study {id}")))?;
    Ok(Json(row))
}

async fn create_case_study(
    State(state): State<AppState>,
    Json(payload): Json<HeroCaseStudyCreate>,
) -> Result<(StatusCode, Json<HeroCaseStudyModel>)> {
    let db = db_ref(&state)?;
    let active = HeroCaseStudyActiveModel {
        id: Set(Uuid::new_v4()),
        title: Set(payload.title),
        role: Set(payload.role),
        time_to_ship: Set(payload.time_to_ship),
        framework: Set(payload.framework),
        problem: Set(payload.problem),
        constraint: Set(payload.constraint),
        result: Set(payload.result),
        order: Set(payload.order),
        visible: Set(payload.visible),
    };
    let model = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(model)))
}

async fn update_case_study(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<HeroCaseStudyUpdate>,
) -> Result<Json<HeroCaseStudyModel>> {
    let db = db_ref(&state)?;
    let existing = HeroCaseStudy::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("hero case study {id}")))?;
    let mut active: HeroCaseStudyActiveModel = existing.into();
    if let Some(v) = payload.title {
        active.title = Set(v);
    }
    if let Some(v) = payload.role {
        active.role = Set(Some(v));
    }
    if let Some(v) = payload.time_to_ship {
        active.time_to_ship = Set(Some(v));
    }
    if let Some(v) = payload.problem {
        active.problem = Set(v);
    }
    if let Some(v) = payload.constraint {
        active.constraint = Set(v);
    }
    if let Some(v) = payload.result {
        active.result = Set(v);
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

async fn delete_case_study(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = HeroCaseStudy::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("hero case study {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}
