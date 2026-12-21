use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Extension, Json};
use serde_json::{json, Value};
use shared::warrior::Warrior;
use uuid::Uuid;

use shared::equipment::weapon::OptionalMutableWeapon;
use shared::health::{IsDead, IsUnconscious};
use shared::player::Player;
use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;

use crate::http::transaction::{begin_transaction, commit_transaction};
use crate::repository::sql_repository::{RepositoryReadTrx, RepositorySearchTrx};
use crate::repository::sql_repository::warriors::{WarriorsRepository, WarriorsSearchParams};
use crate::{
	http::app::AppState,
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

	let mut trx = begin_transaction("register_warriors", &state).await?;
	let warriors_repo = WarriorsRepository::new(state.db_pool());
	let player_warriors = warriors_repo.search_trx(
		&WarriorsSearchParams { player_uuids: vec![player.uuid().clone()]},
		&mut trx,
	).await.map_err(|err| {
		eprintln!("[ERROR][register_warriors] Failed to read warriors for player {}:\n{err}", player.uuid());
		StatusCode::INTERNAL_SERVER_ERROR
	})?;
	for warrior in warriors_uuids.iter() {
		if !player_warriors.contains(&warrior) {
			eprintln!("[WARN][register_warriors] Warrior {} not found for player {}", warrior, player.uuid());
			return Err(StatusCode::NOT_FOUND);
		}
	}
	let repo = TournamentsWarriorsRepository::new(state.db_pool());
	let registerer = ContestantsRegisterer::new(repo);
	for warrior_uuid in warriors_uuids {
		let warrior = warriors_repo.read_trx(&warrior_uuid, &mut trx).await.map_err(|err| {
			eprintln!("[ERROR][register_warriors] Failed to read warrior {}:\n{err}", warrior_uuid);
			StatusCode::INTERNAL_SERVER_ERROR
		})?;
		let mut warrior = Warrior::try_from(warrior).map_err(|err| {
			eprintln!("[ERROR][register_warriors] Invalid model for warrior {}:\n{err}", warrior_uuid);
			StatusCode::INTERNAL_SERVER_ERROR
		})?;
		if warrior.is_dead() | warrior.is_unconscious() | warrior.weapon().is_none() {
			eprintln!("[WARN][register_warriors] Warrior {} can not go to a tournament", warrior.uuid());
			return Err(StatusCode::NOT_ACCEPTABLE)
		}
		if let Err(err) = registerer.register_contestant(player.uuid(), &mut tournament, &mut warrior).await {
			eprintln!("[ERROR][register_warriors] Failed to register contestant {}:\n{err:?}", warrior.uuid());
			return Err(StatusCode::INTERNAL_SERVER_ERROR)
		}
	}

	commit_transaction("register_warriors", trx).await?;

	Ok(Json(json!(())))
}