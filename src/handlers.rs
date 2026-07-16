use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use uuid::Uuid;

use crate::{
    models::{CreateUser, User},
    state::AppState,
};

pub async fn get_users(
    State(state): State<AppState>,
) -> Json<Vec<User>> {
    let users = state.lock().unwrap();
    Json(users.clone())
}

pub async fn get_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<User>, StatusCode> {

    let users = state.lock().unwrap();

    let user = users
        .iter()
        .find(|u| u.id == id)
        .cloned()
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(user))
}

pub async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), StatusCode> {

    let mut users = state.lock().unwrap();

    let user = User {
        id: Uuid::new_v4(),
        name: payload.name,
        email: payload.email,
    };

    users.push(user.clone());

    Ok((StatusCode::CREATED, Json(user)))
}

pub async fn update_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<CreateUser>,
) -> Result<Json<User>, StatusCode> {

    let mut users = state.lock().unwrap();

    let user = users
        .iter_mut()
        .find(|u| u.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;

    user.name = payload.name;
    user.email = payload.email;

    Ok(Json(user.clone()))
}

pub async fn delete_user(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> StatusCode {

    let mut users = state.lock().unwrap();

    let before = users.len();

    users.retain(|u| u.id != id);

    if before == users.len() {
        StatusCode::NOT_FOUND
    } else {
        StatusCode::NO_CONTENT
    }
}