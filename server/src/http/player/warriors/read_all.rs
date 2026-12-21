use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{json, Value};
use shared::{player::Player, unique_entity::UniqueEntity};

use crate::{http::{app::AppState, transaction::{begin_transaction, commit_transaction}}, repository::sql_repository::{RepositorySearchTrx, warriors::WarriorsSearchParams}};
use crate::repository::sql_repository::warriors::WarriorsRepository;
use crate::warrior::WarriorManager;

pub async fn read_all_warriors(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
) -> Result<Json<Value>, StatusCode> {
    let warriors_repo = WarriorsRepository::new(state.db_pool());
    let warriors_manager = WarriorManager::new(&warriors_repo);

    let mut trx = begin_transaction("read_all_warriors", &state).await?;
    
    let player_warriors = warriors_repo.search_trx(
        &WarriorsSearchParams { player_uuids: vec![player.uuid().clone()]},
        &mut trx,
    ).await.map_err(|err| {
        eprintln!("[ERROR][read_all_warriors] Failed to read warriors for player {}\n{err}", player.uuid());
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let warriors = warriors_manager.apply_passive_healing(&player_warriors, &mut trx).await.map_err(|err| {
        eprintln!("[ERROR][read_all_warriors] Failed to apply passive healing:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    commit_transaction("read_all_warriors", trx).await?;

    Ok(Json(json!(warriors)))
}