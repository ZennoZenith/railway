use axum::{Router, routing::get};
use lib_core::model::ModelManager;
use lib_web::handlers::web::auth;

// region:    --- Modules
mod routes_fragmant;
pub mod routes_static;

// endregion: --- Modules

pub fn routes(mm: ModelManager) -> Router {
    Router::new()
        .route("/login", get(auth::render_login))
        .route("/register", get(auth::render_register))
        // .nest_service("/fragmant", routes_fragmant::routes(mm.clone()))
        .with_state(mm)
}
