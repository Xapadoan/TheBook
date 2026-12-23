use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use chrono::Utc;
use serde_json::{json, Value};
use shared::{player::Player, unique_entity::UniqueEntity};

use crate::{http::{app::AppState, transaction::{begin_transaction, commit_transaction}}, replay::{ReadReplayTournamentUsecase, Replay}, repository::sql_repository::{RepositorySearchTrx, RepositoryUpdateTrx, players_replays::{PlayersReplaysRepository, PlayersReplaysSearchParams, UpdatePlayerReplaySchema}}};

#[axum::debug_handler]
pub async fn read_replay_tournament(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
    Extension(replay): Extension<Replay>,
) -> Result<Json<Value>, StatusCode> {
    let read_usecase = ReadReplayTournamentUsecase::new();
    let tournament = read_usecase.exec(replay.uuid()).map_err(|err| {
        eprintln!("[ERROR][read_replay_tournament] Failed to read tournament:\n{err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let mut trx = begin_transaction("read_replay", &state).await?;

    let players_replays_repo = PlayersReplaysRepository::new();
    let replay_uuids = players_replays_repo.search_trx(
        &PlayersReplaysSearchParams::new(
            Some(vec![player.uuid().clone()]),
            Some(vec![replay.uuid().clone()]),
            None,
        ),
        &mut trx
    ).await.map_err(|err| {
        eprintln!("[ERROR][read_replay] Failed to search player repo:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    if replay_uuids.len() != 1 {
        return Err(StatusCode::NOT_FOUND);
    }
    let update_schema = UpdatePlayerReplaySchema::new(Utc::now());
    players_replays_repo.update_trx(&replay_uuids[0], &update_schema, &mut trx).await.map_err(|err| {
        eprintln!("[ERROR][read_replay] Failed to update replay {}:\n{err:?}", replay.uuid());
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    commit_transaction("read_replay", trx).await?;
    Ok(Json(json!(tournament)))
}