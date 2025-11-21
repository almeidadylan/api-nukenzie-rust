use axum::{routing::{get, post, put, delete}, Router};
use crate::{AppState, controllers::users as controller};

pub fn app_router (state: AppState) -> Router {
    Router::new()
        .route("/", get( controller::list_all_users_controller::list_all_users_controller()))
        .with_state(state)
        .route("/hello", get( "Hello, World!"))
}

/*
use axum::{routing::{get, post, put, delete}, Router};
use tower_http::trace::TraceLayer;

use crate::{controllers::todos_controller as c, state::AppState};

pub fn app_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/todos", get(c::list_todos).post(c::create_todo))
        .route("/todos/:id", get(c::get_todo).put(c::update_todo).delete(c::delete_todo))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
}
*/