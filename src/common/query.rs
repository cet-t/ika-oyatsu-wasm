use axum::{
    extract::{Path, State},
    http::header,
    response::{IntoResponse, Response as AxumResponse},
};

use crate::{data::Response, state::AppState};

pub async fn get_url_builder() -> Response {
    crate::common::url_builder()
}

pub async fn get_docs() -> Response {
    crate::common::docs()
}

pub async fn get_not_found() -> Response {
    crate::helper::not_found_html()
}

#[worker::send]
pub async fn get_image(
    State(AppState { env, .. }): State<AppState>,
    Path(name): Path<String>,
) -> AxumResponse {
    match crate::img::load_combined(&env, &name).await {
        Ok(Some(png)) => (
            [
                (header::CONTENT_TYPE, "image/png"),
                (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
            ],
            png,
        )
            .into_response(),
        Ok(None) => crate::helper::not_found_html().into_response(),
        Err(_) => crate::helper::error_response().into_response(),
    }
}
