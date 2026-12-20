use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Extension, Json};
use serde_json::{json, Value};
use uuid::Uuid;

use shared::equipment::weapon::OptionalMutableWeapon;
use shared::health::{IsDead, IsUnconscious};
use shared::player::Player;
use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;

use crate::{
    http::app::AppState,
    player::PlayerManager,
    repository::sql_repository::tournaments_warriors::TournamentsWarriorsRepository,
    tournament::ContestantsRegisterer,
};

pub async fn register_warriors(
    Extension(player): Extension<Player>,
    Extension(mut tournament): Extension<Tournament>,
    State(state): State<Arc<AppState>>,
    Json(warriors_uuids): Json<Vec<Uuid>>,
) -> Result<Json<Value>, StatusCode> {
    if let Some(_) = tournament.started_at() {
        eprintln!("[WARN][register_warriors] Tournament is over");
        return Err(StatusCode::NOT_ACCEPTABLE);
    }
    let manager = PlayerManager::new(&player);
    let repo = TournamentsWarriorsRepository::new(state.db_pool());
    let registerer = ContestantsRegisterer::new(repo);
    for warrior_uuid in warriors_uuids {
        if let Some(warrior) = manager.read_warrior(&warrior_uuid) {
            if warrior.is_dead() | warrior.is_unconscious() | warrior.weapon().is_none() {
                eprintln!("[WARN][register_warriors] Warrior {} can not go to a tournament", warrior.uuid());
                return Err(StatusCode::NOT_ACCEPTABLE)
            }
            let mut warrior = warrior.clone();
            if let Err(err) = registerer.register_contestant(player.uuid(), &mut tournament, &mut warrior).await {
                eprintln!("[ERROR][register_warriors] Failed to register contestant {}:\n{err:?}", warrior.uuid());
                return Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }

    Ok(Json(json!(())))
}