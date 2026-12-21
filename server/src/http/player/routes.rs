use std::sync::Arc;

use axum::{routing::get, Router};

use crate::http::{app::AppState, middlewares::session_auth, player::{inventory::player_inventory_routes, replays::player_replays_routes}};

use super::{
    read::read_player,
    tournaments::player_tournaments_routes,
    warriors::player_warriors_routes,
};

pub fn player_routes(app_state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(read_player))
        .nest("/inventory", player_inventory_routes(app_state.clone()))
        .nest("/tournaments", player_tournaments_routes(app_state.clone()))
        .nest("/warriors", player_warriors_routes(app_state.clone()))
        .nest("/replays", player_replays_routes())
        .layer(axum::middleware::from_fn_with_state(app_state, session_auth))
}
