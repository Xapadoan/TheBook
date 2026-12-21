use std::sync::Arc;

use axum::{Extension, extract::{Request, State}, http::StatusCode, middleware::Next, response::Response};
use shared::{player::Player, unique_entity::UniqueEntity};

use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::player::inventory::ReadPlayerInventoryUsecase;
use crate::repository::{sql_repository::players_inventories::PlayersInventoriesRepository};

#[axum::debug_middleware]
pub async fn get_player_inventory(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
    mut req: Request,
    next: Next
) -> Result<Response, StatusCode> {
    let mut trx = begin_transaction("get_player_inventory", &state).await?;

    let repo = PlayersInventoriesRepository::new(state.db_pool());
    let usecase = ReadPlayerInventoryUsecase::new(&repo, &mut trx);

    let inventory = usecase.exec(player.uuid()).await.map_err(|err| {
        println!("[ERROR][get_player_inventory] {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    commit_transaction("get_player_inventory", trx).await?;

    req.extensions_mut().insert(inventory);

    Ok(next.run(req).await)
}