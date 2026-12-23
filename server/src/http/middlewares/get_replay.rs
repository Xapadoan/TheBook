use axum::{
    extract::{Path, Request},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::replay::Replay;

pub async fn get_replay(
    Path(replay_uuid): Path<Uuid>,
    mut req: Request,
    next: Next
) -> Result<Response, StatusCode> {
    let replay = Replay::new(replay_uuid);

    req.extensions_mut().insert(replay);
    Ok(next.run(req).await)
}