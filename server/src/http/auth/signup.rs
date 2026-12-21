use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Json};
use serde::Deserialize;
use serde_json::{json, Value};
use shared::unique_entity::UniqueEntity;

use crate::auth::SessionManager;
use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::repository::sql_repository::players_inventories::{CreatePlayerInventorySchema, PlayersInventoriesRepository};
use crate::repository::sql_repository::warriors::WarriorsRepository;
use crate::repository::sql_repository::{RepositoryCreateTrx, players::{CreatePlayerSchema, PlayersRepository}};

#[derive(Debug, Deserialize)]
pub struct SignUpPayload {
    username: String,
}

#[axum::debug_handler]
pub async fn signup(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<SignUpPayload>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = begin_transaction("signup", &state).await?;

    let players_repo = PlayersRepository::new();
    let player = players_repo.create_trx(
        &CreatePlayerSchema::new(&payload.username),
        &mut trx
    ).await.map_err(|err| {
        eprintln!("[ERROR][signup] Failed to create player:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let mut i = 0;
    let warriors_repo = WarriorsRepository::new(state.db_pool());
    while i < 8 {
        warriors_repo.create_random_trx(player.uuid(), &mut trx).await.map_err(|err| {
            eprintln!("[ERROR][signup] Failed to create warriors:\n{err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
        i += 1;
    }

    let inventory_repo = PlayersInventoriesRepository::new(state.db_pool());
    inventory_repo.create_trx(&CreatePlayerInventorySchema::new(&player.uuid().to_string()), &mut trx).await.map_err(|err| {
        eprintln!("[ERROR][signup] Failed to create player inventory:\n{err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let session_manager = SessionManager::build();
    if let Err(err) = session_manager {
        eprintln!("[ERROR][500] /auth/signup:\n{err}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let session_manager = session_manager.unwrap();
    let session = session_manager.create_session(player.uuid()).await;
    if let Err(err) = session {
        eprintln!("[ERROR][500] /auth/signup:\n{err}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    commit_transaction("signup", trx).await?;

    Ok(Json(json!(session.unwrap())))
}