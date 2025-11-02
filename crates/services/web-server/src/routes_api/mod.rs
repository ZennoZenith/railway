use axum::Router;
use lib_core::model::ModelManager;
use lib_web::handlers::api::fallback;
use std::time::Duration;
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};

// region:    --- Modules
mod routes_login;
mod routes_railway;

// endregion: --- Modules

pub fn routes(mm: ModelManager) -> Router {
    let governor_conf = GovernorConfigBuilder::default()
        .per_millisecond(lib_web::web_config().RATE_LIMITING_PER_MILLISECONDS)
        .burst_size(lib_web::web_config().RATE_LIMITING_BURST)
        .finish()
        .unwrap();

    let governor_limiter = governor_conf.limiter().clone();
    let interval = Duration::from_secs(60);

    // a separate background task to clean up
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(interval);
            tracing::info!(
                "rate limiting storage size: {}",
                governor_limiter.len()
            );
            governor_limiter.retain_recent();
        }
    });

    Router::new()
        .merge(routes_railway::routes(mm.clone()))
        .merge(routes_login::routes(mm))
        .layer(GovernorLayer::new(governor_conf))
        .fallback(fallback)
}
