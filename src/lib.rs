mod common;
mod data;
mod fetch;
mod helper;
mod img;
mod rgb;
mod splatoon;
mod state;

use std::sync::{Arc, LazyLock};

use axum::{Router, routing::get};
use tokio::sync::Mutex;
use tower_service::Service;
use worker::*;

use crate::{
    splatoon::{schedule, weapon},
    state::{AppCache, AppState},
};

static CACHE: LazyLock<Arc<Mutex<AppCache>>> =
    LazyLock::new(|| Arc::new(Mutex::new(AppCache::new())));

fn router(env: Env) -> Router {
    Router::new()
        .route("/", get(common::get_url_builder))
        .route("/docs", get(common::get_docs))
        .route("/open", get(schedule::get_open_now))
        .route("/regular", get(schedule::get_regular_now))
        .route("/open/{*schedule}", get(schedule::get_open_schedule))
        .route("/regular/{*schedule}", get(schedule::get_regular_schedule))
        .route("/weapon", get(weapon::get_weapon))
        .route("/shared-assets/imgs/res/{name}", get(common::get_image))
        .fallback(common::get_not_found)
        .with_state(AppState::new(CACHE.clone(), env))
}

#[event(fetch)]
async fn fetch(
    req: HttpRequest,
    env: Env,
    _ctx: Context,
) -> Result<axum::http::Response<axum::body::Body>> {
    Ok(router(env).call(req).await?)
}
