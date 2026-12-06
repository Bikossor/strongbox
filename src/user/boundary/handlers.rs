use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use uuid::Uuid;

use crate::{
    AppState,
    common::crypto::hash_password,
    entity::user,
    errors::ApiError,
    user::boundary::dto::{RegisterUserRequest, RegisterUserResponse},
};

pub async fn post_register_user(
    State(state): State<AppState>,
    Json(payload): Json<RegisterUserRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let existing = user::Entity::find()
        .filter(user::Column::Name.eq(payload.name.as_str()))
        .one(&state.database)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

    if existing.is_some() {
        return Err(ApiError::Conflict);
    }

    let password_hash =
        hash_password(&payload.password).map_err(|_| ApiError::InternalServerError)?;

    let now = Utc::now();
    let new_user = user::ActiveModel {
        id: Set(Uuid::new_v4()),
        name: Set(payload.name),
        password_hash: Set(password_hash),
        created_at: Set(now.into()),
        updated_at: Set(now.into()),
    };

    let created = new_user
        .insert(&state.database)
        .await
        .map_err(|_| ApiError::InternalServerError)?;

    Ok((
        StatusCode::CREATED,
        Json(RegisterUserResponse {
            id: created.id,
            name: created.name,
            created_at: created.created_at.with_timezone(&Utc),
        }),
    ))
}

pub async fn post_login_user() {
    todo!()
}

pub async fn logout() {
    todo!()
}
