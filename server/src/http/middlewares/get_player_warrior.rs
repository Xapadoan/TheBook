use std::sync::Arc;

use axum::{Extension, extract::{Path, Request, State}, http::StatusCode, middleware::Next, response::Response};
use shared::{player::Player, unique_entity::UniqueEntity};
use uuid::Uuid;

use crate::{http::{app::AppState, transaction::{begin_transaction, commit_transaction}}, repository::{RepositoryRead, sql_repository::{RepositorySearchTrx, warriors::{WarriorsRepository, WarriorsSearchParams}}}};

pub async fn get_player_warrior(
	State(state): State<Arc<AppState>>,
	Extension(player): Extension<Player>,
	Path(warrior_uuid): Path<Uuid>,
	mut req: Request,
	next: Next
) -> Result<Response, StatusCode> {
	eprintln!(
		"[DEBUG][get_player_warrior] reading warrior {} for player {}",
		warrior_uuid,
		player.uuid().to_string(),
	);
	let mut trx = begin_transaction("get_player_warrior", &state).await?;

	
	let warriors_repo = WarriorsRepository::new(state.db_pool());
	let player_warriors = warriors_repo.search_trx(
		&WarriorsSearchParams { player_uuids: vec![player.uuid().clone()]},
		&mut trx,
	).await.map_err(|err| {
		eprintln!("[ERROR][get_player_warrior] Failed to get warriors for player {}:\n{err}", player.uuid());
		StatusCode::INTERNAL_SERVER_ERROR
	})?;
	if !player_warriors.contains(&warrior_uuid) {
		eprintln!("[WARN][get_player_warrior] Warrior {} not found", warrior_uuid);
		return Err(StatusCode::NOT_FOUND);
	}
	let warrior = warriors_repo.read(&warrior_uuid).await.map_err(|_| {
		eprintln!("[WARN][get_player_warrior] warrior {} not found", warrior_uuid);
		StatusCode::NOT_FOUND
	})?;

	commit_transaction("get_player_warrior", trx).await?;

	req.extensions_mut().insert(warrior);
	Ok(next.run(req).await)
}