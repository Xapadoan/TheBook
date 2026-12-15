use std::sync::Arc;

use axum::{
    extract::{Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
};
use shared::player::Player;
use uuid::Uuid;

use crate::{
    auth::SessionManager,
    http::app::AppState,
    repository::sql_repository::{RepositoryReadTrx, players::PlayersRepository},
};

pub async fn session_auth(
    headers: HeaderMap,
    State(state): State<Arc<AppState>>,
    mut req: Request,
    next: Next
) -> Result<Response, StatusCode> {
    match get_session_uuid(&headers) {
        Some(uuid) => {
            eprintln!("[DEBUG][session_auth] Reading session {}", uuid.to_string());
            let session_manager = SessionManager::build();
            if session_manager.is_err() {
                eprintln!("[ERROR][session_auth] Failed to create session manager");
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
            let session_manager = session_manager.unwrap();
            let session = session_manager.read_session(&uuid).await;
            if let Err(err) = session {
                eprintln!("[ERROR][session_auth] Session Error: {err}");
                return Err(StatusCode::NOT_FOUND);
            }
            let session = session.unwrap();
            let player_repository = PlayersRepository::new(state.db_pool());
            let mut trx = state.db_pool().begin().await.map_err(|err| {
                eprintln!("[ERROR][session_auth] Failed to begin transaction:\n{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            let player_model = player_repository.read_trx(session.player_uuid(), &mut trx).await.map_err(|err| {
                eprintln!("[ERROR][session_auth] Failed to read player:\n{err:?}");
                StatusCode::NOT_FOUND
            })?;
            let player = Player::try_from(player_model).map_err(|err| {
                eprintln!("[ERROR][session_auth] Player Model Error:\n{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            req.extensions_mut().insert(player);
            Ok(next.run(req).await)
        },
        None => Err(StatusCode::UNAUTHORIZED),
    }
}

fn get_session_uuid(headers: &HeaderMap) -> Option<Uuid> {
    match headers.get("x-session-id") {
        Some(value) => {
            let str = value.to_str();
            if str.is_ok() {
                let session_uuid = Uuid::parse_str(str.unwrap());
                if session_uuid.is_ok() {
                    return Some(session_uuid.unwrap());
                }
            }
            return None;
        },
        None => None,
    }
}
