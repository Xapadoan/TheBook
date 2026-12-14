use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{Value, json};
use shared::{player::Player, unique_entity::UniqueEntity};
use uuid::Uuid;

use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::repository::sql_repository::{RepositoryReadTrx, RepositorySearchTrx};
use crate::repository::sql_repository::players_replays::{PlayersReplaysRepository, PlayersReplaysSearchParams};

#[axum::debug_handler]
pub async fn search_player_replays(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player> 
) -> Result<Json<Value>, StatusCode> {
    let mut trx = begin_transaction("search_player_replays", &state).await?;

    let search_params = PlayersReplaysSearchParams::new(
        Some(vec![player.uuid().clone()]),
        None,
        Some(false),
    );
    let players_replays_repo = PlayersReplaysRepository::new();
    let players_replays_uuids = players_replays_repo.search_trx(&search_params, &mut trx).await.map_err(|err| {
        eprintln!("[ERROR][search_player_replays] Failed to search replays:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let mut uuids = vec![];
    for uuid in players_replays_uuids {
        let replay_model = players_replays_repo.read_trx(&uuid, &mut trx).await.map_err(|err| {
            eprintln!("[ERROR][search_player_replays] Failed to read replay {uuid}:\n{err:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
        let replay_uuid = Uuid::parse_str(&replay_model.replay_uuid).map_err(|err| {
            eprintln!("[ERROR][search_player_replays] Failed to parse replay uuid {}:\n{err:?}", replay_model.uuid);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
        uuids.push(replay_uuid);
    }

    commit_transaction("search_player_replays", trx).await?;

    Ok(Json(json!(uuids)))
}