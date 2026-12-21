use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::{Extension, Json};
use serde_json::{json, Value};
use shared::equipment::weapon::OptionalMutableWeapon;
use shared::inventory::Item;
use shared::player::Player;
use shared::unique_entity::UniqueEntity;
use shared::warrior::body::body_part::PROTECTABLE_BODY_PARTS;
use shared::warrior::{Warrior};

use crate::http::app::AppState;
use crate::player::inventory::ReadPlayerInventoryUsecase;
use crate::player::warriors::TakeProtections;
use crate::repository::sql_repository::{RepositoryDeleteTrx, RepositoryUpdateTrx};
use crate::repository::sql_repository::players_inventories::{CreatePlayerInventorySlotSchema, PlayersInventoriesRepository, UpdatePlayerInventorySchema};
use crate::repository::sql_repository::warriors::WarriorsRepository;

pub async fn remove_warrior(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
    Extension(mut warrior): Extension<Warrior>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = state.db_pool().begin().await.map_err(|err| {
        eprintln!("[ERROR][remove_warrior] Failed to begin transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let inventory_repo = PlayersInventoriesRepository::new(state.db_pool());
    let get_inventory_usecase = ReadPlayerInventoryUsecase::new(&inventory_repo, &mut trx);
    let inventory = get_inventory_usecase.exec(player.uuid()).await.map_err(|err| {
        eprintln!("[ERROR][remove_warrior] {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let protections = warrior.take_protections(PROTECTABLE_BODY_PARTS.iter().collect());
    let mut inventory_slot_schemes:Vec<CreatePlayerInventorySlotSchema> = protections
        .into_iter()
        .map(|p| {
            CreatePlayerInventorySlotSchema::from_item(inventory.uuid(), &Item::Protection(p))
        })
        .collect();
    if let Some(weapon) = warrior.weapon_mut().take() {
    inventory_slot_schemes.push(
        CreatePlayerInventorySlotSchema::from_item(inventory.uuid(), &Item::Weapon(weapon))
    )
    }
    let warrior_repo = WarriorsRepository::new(state.db_pool());
    if warrior_repo.delete_trx(warrior.uuid(), &mut trx).await.is_err() {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let inventory_scheme = UpdatePlayerInventorySchema::new(
        inventory.gold(),
        inventory_slot_schemes,
        vec![]
    );

    if inventory_repo.update_trx(inventory.uuid(), &inventory_scheme, &mut trx).await.is_err() {
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    if let Err(err) = trx.commit().await {
        eprintln!("[ERROR][remove_warrior] Failed to commit transaction:\n{err:?}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR)
    }
    Ok(Json(json!(())))
}
