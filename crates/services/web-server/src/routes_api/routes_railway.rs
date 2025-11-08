use axum::Router;
use axum::routing::get;
use lib_core::model::ModelManager;
use lib_web::handlers::api::handlers_login;

pub fn routes(mm: ModelManager) -> Router {
    Router::new()
        .route("/station", get(handlers_login::api_login_handler)) // FIX: dummy route
        .with_state(mm.clone())
}
