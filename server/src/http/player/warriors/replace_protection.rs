use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{json, Value};
use shared::equipment::protection::Protection;
use shared::inventory::{Inventory, Item, MutableItemsMap};
use shared::player::Player;
use shared::unique_entity::UniqueEntity;
use shared::warrior::{Warrior, body::{HasBody, body_part::BodyPartKind}};

use uuid::Uuid;

use crate::http::{app::AppState, transaction::{begin_transaction, commit_transaction}};
use crate::player::inventory::ReadPlayerInventoryUsecase;
use crate::player::warriors::ReplaceProtection;
use crate::repository::{sql_repository::{RepositoryUpdateTrx, bodies::{BodiesRepository, UpdateBodySchema}, players_inventories::{CreatePlayerInventorySlotSchema, PlayersInventoriesRepository, UpdatePlayerInventorySchema}}};

pub async fn replace_protection(
    State(state): State<Arc<AppState>>,
    Extension(player): Extension<Player>,
    Extension(mut warrior): Extension<Warrior>,
    Json((body_part_kind, inventory_slot)): Json<(BodyPartKind, Uuid)>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = begin_transaction("replace_protection", &state).await?;

    let inventories_repo = PlayersInventoriesRepository::new(state.db_pool());
    let read_inventory_usecase = ReadPlayerInventoryUsecase::new(&inventories_repo, &mut trx);
    let mut inventory = read_inventory_usecase.exec(player.uuid()).await.map_err(|err| {
        eprintln!("[ERROR][replace_protection] {err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let new_protection = take_protection(&mut inventory, &inventory_slot);
    if let None = new_protection { return Err(StatusCode::NOT_FOUND); }
    let new_protection = new_protection.unwrap();

    let mut protections_to_store: Vec<CreatePlayerInventorySlotSchema> = vec![];
    let protection_to_store = warrior.replace_protection(&body_part_kind, new_protection);
    if let Some(protection) = protection_to_store {
        let model = CreatePlayerInventorySlotSchema::from_item(
            inventory.uuid(), 
            &Item::Protection(protection),
        );
        protections_to_store.push(model);
    }


    let warriors_repo = BodiesRepository::new();
    let warrior_model = UpdateBodySchema::from(warrior.body());
    warriors_repo.update_trx(warrior.uuid(), &warrior_model, &mut trx).await
        .map_err(|err| {
            eprintln!("[ERROR][replace_protection] Failed to update warrior {}:\n{err}", warrior.uuid());
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let inventory_schema = UpdatePlayerInventorySchema::new(
        inventory.gold(),
        protections_to_store,
        vec![inventory_slot]
    );
    inventories_repo.update_trx(inventory.uuid(), &inventory_schema, &mut trx).await
        .map_err(|err| {
            eprintln!("[ERROR][replace_protection] Failed to update player inventory {}:\n{err:?}", inventory.uuid());
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    commit_transaction("replace_protection", trx).await?;

    Ok(Json(json!(())))
}

fn take_protection(inventory: &mut Inventory, slot: &Uuid) -> Option<Protection> {
    let new_protection = inventory.remove_item(slot);
    if let None = new_protection {
        eprintln!(
            "[WARN] Item {} not found in inventory {}",
            slot,
            inventory.uuid(),
        );
        return None;
    }
    let new_protection = Protection::try_from(new_protection.unwrap());
    if let Err(e) = new_protection {
        eprintln!(
            "[WARN] Item {} couldn't be converted to a protection:\n{e}",
            slot,
        );
        return None;
    }
    Some(new_protection.unwrap())
}
