use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Extension, Json};
use serde_json::{json, Value};
use shared::{tournament::contestant::TournamentContestant, unique_entity::UniqueEntity, warrior::Warrior};

use crate::{http::app::AppState, repository::{sql_repository::{RepositoryUpdateTrx, warriors::{UpdateWarriorSchema, WarriorsRepository}}}};

pub async fn remove_warrior_from_replay(
    Extension(mut warrior): Extension<Warrior>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = state.db_pool().begin().await.map_err(|err| {
        eprintln!("[ERROR][remove_warrior_from_replay] Failed to begin transaction:\n{err:?}");
        return StatusCode::INTERNAL_SERVER_ERROR
    })?;
    warrior.set_current_tournament(None);
    let uuid = warrior.uuid().clone();
    let schema = UpdateWarriorSchema::from(&warrior);
    let repo = WarriorsRepository::new(state.db_pool());
    if repo.update_trx(&uuid, &schema, &mut trx).await.is_err() {
        return Err(StatusCode::INTERNAL_SERVER_ERROR)
    }

    trx.commit().await.map_err(|err| {
        eprintln!("[ERROR][remove_warrior_from_replay] Failed to commit transaction:\n{err:?}");
        return StatusCode::INTERNAL_SERVER_ERROR
    })?;
    Ok(Json(json!(())))
}
