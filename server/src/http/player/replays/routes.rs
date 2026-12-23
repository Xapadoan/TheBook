use std::sync::Arc;

use axum::{Router, routing::get};

use crate::http::{app::AppState, middlewares::get_replay};
use super::{read::read_replay_tournament, search::search_player_replays};

pub fn player_replays_routes() -> Router<Arc<AppState>> {
    let single_replay_routes = Router::new()
        .route("/", get(read_replay_tournament))
        .layer(axum::middleware::from_fn(get_replay));
    Router::new()
        .route("/", get(search_player_replays))
        .nest("/:replay_uuid", single_replay_routes)
}