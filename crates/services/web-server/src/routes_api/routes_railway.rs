use axum::Router;
use axum::routing::get;
use lib_core::model::ModelManager;
use lib_web::handlers::api::handlers_state;

pub fn routes(mm: ModelManager) -> Router {
    Router::new()
        .route("/state", get(handlers_state::get_handler))
        .with_state(mm.clone())
}
