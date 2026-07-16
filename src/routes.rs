use axum::{
    routing::get,
    Router,
};

use crate::{
    handlers::*,
    state::AppState,
};

pub fn create_router(state: AppState) -> Router {

    Router::new()
        .route(
            "/users",
            get(get_users)
                .post(create_user),
        )
        .route(
            "/users/{id}",
            get(get_user)
                .put(update_user)
                .delete(delete_user),
        )
        .with_state(state)
}