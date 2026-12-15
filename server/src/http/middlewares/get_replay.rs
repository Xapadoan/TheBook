use axum::{
    extract::{Path, Request},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::replay::ReplayManager;

pub async fn get_replay(
    Path(replay_uuid): Path<Uuid>,
    mut req: Request,
    next: Next
) -> Result<Response, StatusCode> {
    let manager = ReplayManager::new(replay_uuid);
    let replay = manager.get_replay();
    if replay.is_err() {
        return Err(StatusCode::NOT_FOUND);
    }

    req.extensions_mut().insert(replay.unwrap());
    Ok(next.run(req).await)
}