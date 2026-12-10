use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Extension, Json};
use serde_json::{json, Value};
use shared::{player::Player, unique_entity::UniqueEntity};

use crate::{http::app::AppState, replay::repository::ReplaysRepository};

#[axum::debug_handler]
pub async fn new_replays(
    Extension(player): Extension<Player>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    // This should be a PlayerReplaysRepository, making a link between a player and a replay.
    let repo = ReplaysRepository::new(state.db_pool());
    match repo.list_for_player(player.uuid()).await {
        Ok(map) => Ok(Json(json!(map))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
