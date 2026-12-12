use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{json, Value};
use shared::{player::Player, unique_entity::UniqueEntity, warrior::WarriorCollection};
use uuid::Uuid;

use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::repository::sql_repository::warriors::WarriorsRepository;
use crate::warrior::WarriorManager;

pub async fn read_all_warriors(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
) -> Result<Json<Value>, StatusCode> {
    let uuids: Vec<Uuid> = player.warriors().iter().map(|w| {
        w.uuid().clone()
    }).collect();

    let warriors_repo = WarriorsRepository::new(state.db_pool());
    let warriors_manager = WarriorManager::new(&warriors_repo);

    let mut trx = begin_transaction("read_all_warriors", &state).await?;

    let warriors = warriors_manager.apply_passive_healing(&uuids, &mut trx).await.map_err(|err| {
        eprintln!("[ERROR][read_all_warriors] Failed to apply passive healing:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    commit_transaction("read_all_warriors", trx).await?;

    Ok(Json(json!(warriors)))
}