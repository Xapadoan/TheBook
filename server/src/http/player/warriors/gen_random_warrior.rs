use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Json};
use log::warn;
use serde_json::{json, Value};
use shared::player::Player;
use shared::unique_entity::UniqueEntity;

use crate::http::app::AppState;
use crate::http::transaction::begin_transaction;
use crate::repository::sql_repository::RepositorySearchTrx;
use crate::repository::sql_repository::warriors::{WarriorsRepository, WarriorsSearchParams};

pub async fn gen_random_warrior(
    Extension(player): Extension<Player>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let repo = WarriorsRepository::new(state.db_pool());
    let mut trx = begin_transaction("gen_random_warrior", &state).await?;
    let player_warriors = repo.search_trx(
        &WarriorsSearchParams { player_uuids: vec![player.uuid().clone()]},
        &mut trx,
    ).await.map_err(|err| {
        eprintln!("[ERROR][gen_random_warrior] Failed to get warrior for player {}:\n{err}", player.uuid());
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    if player_warriors.len() > 7 {
        let uuid = player.uuid();
        warn!("Player {uuid} tried to gen a new warrior but has already 8 of them");
        return Err(StatusCode::NOT_ACCEPTABLE)
    }
    let created_warrior = repo.create_random(player.uuid()).await;
    if let Err(err) = created_warrior {
        eprintln!("[ERROR] Failed to gen random warrior:\n{err:?}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    Ok(Json(json!(created_warrior.unwrap())))
}
