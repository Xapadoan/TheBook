use axum::{Extension, Json, http::StatusCode};
use serde_json::{json, Value};

use shared::inventory::Inventory;

#[axum::debug_handler]
pub async fn read_player_inventory(
    Extension(inventory): Extension<Inventory>,
) -> Result<Json<Value>, StatusCode> {
    Ok(Json(json!(inventory)))
}