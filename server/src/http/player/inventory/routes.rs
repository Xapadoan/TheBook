use std::sync::Arc;

use axum::{Router, routing::{get, patch}};

use crate::http::{app::AppState, middlewares::get_player_inventory};

use super::{read::read_player_inventory, buy_item::buy_item, sell_item::sell_item};

pub fn player_inventory_routes(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(read_player_inventory))
        .route("/buy-item/:slot_uuid", patch(buy_item))
        .route("/sell-item/:slot_uuid", patch(sell_item))
        .layer(axum::middleware::from_fn_with_state(state, get_player_inventory))
}