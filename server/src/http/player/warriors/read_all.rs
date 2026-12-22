use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use futures::future::try_join_all;
use serde_json::{json, Value};
use shared::{player::Player, unique_entity::UniqueEntity, warrior::Warrior};

use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::repository::RepositoryRead;
use crate::repository::sql_repository::{RepositorySearchTrx, warriors::{WarriorsRepository, WarriorsSearchParams}};
use crate::warrior::ApplyPassiveHealingUsecase;

pub async fn read_all_warriors(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
) -> Result<Json<Value>, StatusCode> {
    let warriors_repo = WarriorsRepository::new(state.db_pool());
    let mut trx = begin_transaction("read_all_warriors", &state).await?;

    let player_warriors = warriors_repo.search_trx(
        &WarriorsSearchParams { player_uuids: vec![player.uuid().clone()]},
        &mut trx,
    ).await.map_err(|err| {
        eprintln!("[ERROR][read_all_warriors] Failed to read warriors for player {}\n{err}", player.uuid());
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let apply_passive_healing_usecase = ApplyPassiveHealingUsecase::new(
        &warriors_repo,
        &mut trx,
    );
    apply_passive_healing_usecase.exec(&player_warriors).await
        .map_err(|err| {
            println!("[ERROR][read_all_warriors] {err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    
    commit_transaction("read_all_warriors", trx).await?;

    let warriors: Vec<Warrior> = try_join_all(player_warriors.into_iter().map(async |uuid| {
        warriors_repo.read(&uuid).await
            .map_err(|err| {
                eprintln!("[ERROR][read_all_warriors] Failed to read warrior {} for player {}:\n{err}", uuid, player.uuid());
                StatusCode::INTERNAL_SERVER_ERROR
            })
    })).await?;

    Ok(Json(json!(warriors)))
}