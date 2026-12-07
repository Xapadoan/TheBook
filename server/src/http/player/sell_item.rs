use std::sync::Arc;

use axum::{Extension, Json, extract::{Path, State}, http::StatusCode};
use serde_json::{json, Value};
use shared::{inventory::{GoldValue, HasInventory, HasMutableInventory}, player::Player, unique_entity::UniqueEntity};

use crate::{http::app::AppState, repository::sql_repository::players_inventories::{PlayersInventoriesRepository, UpdatePlayerInventorySchema}};

#[axum::debug_handler]
pub async fn sell_item(
    State(state): State<Arc<AppState>>,
    Extension(mut player): Extension<Player>,
    Path(slot_uuid): Path<uuid::Uuid>,
) -> Result<Json<Value>, StatusCode> {
    let item = player.inventory_mut().items_mut().remove(&slot_uuid);
    if item.is_none() {
        return Err(StatusCode::NOT_FOUND)
    }

    let item = item.unwrap();
    let item_value = item.gold_value() * 2 / 3;

    let update_inventory_schema = UpdatePlayerInventorySchema::new(
        player.inventory().gold() + item_value,
        vec![],
        vec![slot_uuid]
    );
    let repo = PlayersInventoriesRepository::new(state.db_pool());
    if let Err(err) = repo.update_for_player(player.uuid(), update_inventory_schema).await {
        println!("[ERROR] {err:?}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    Ok(Json(json!(())))
}