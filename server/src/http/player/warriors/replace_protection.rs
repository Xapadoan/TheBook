use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{json, Value};
use shared::{
    equipment::protection::Protection, inventory::{HasInventory, HasMutableInventory, Item, MutableItemsMap}, name::Name, player::Player, unique_entity::UniqueEntity, warrior::{Warrior, body::{HasBody, body_part::BodyPartKind}},
};
use uuid::Uuid;

use crate::{
    http::{app::AppState, transaction::{begin_transaction, commit_transaction}}, player::warriors::ReplaceProtection, repository::{Repository, sql_repository::{RepositoryUpdateTrx, bodies::{BodiesRepository, UpdateBodySchema}, players_inventories::{CreatePlayerInventorySlotSchema, PlayersInventoriesRepository, UpdatePlayerInventorySchema}, warriors::{UpdateWarriorSchema, WarriorsRepository}}}, warrior::WarriorManager,
};

pub async fn replace_protection(
    State(state): State<Arc<AppState>>,
    Extension(mut player): Extension<Player>,
    Extension(mut warrior): Extension<Warrior>,
    Json((body_part_kind, inventory_slot)): Json<(BodyPartKind, Uuid)>,
) -> Result<Json<Value>, StatusCode> {
    let new_protection = take_protection_from_player(&mut player, &inventory_slot);
    if let None = new_protection { return Err(StatusCode::NOT_FOUND); }
    let new_protection = new_protection.unwrap();
    println!("New Protection: {}", new_protection.name());

    let mut protections_to_store: Vec<CreatePlayerInventorySlotSchema> = vec![];
    let protection_to_store = warrior.replace_protection(&body_part_kind, new_protection);
    if let Some(protection) = protection_to_store {
        let model = CreatePlayerInventorySlotSchema::from_item(
            player.inventory().uuid(), 
            &Item::Protection(protection),
        );
        protections_to_store.push(model);
    }

    let mut trx = begin_transaction("replace_protection", &state).await?;

    let warriors_repo = BodiesRepository::new();
    let warrior_model = UpdateBodySchema::from(warrior.body());
    warriors_repo.update_trx(warrior.uuid(), &warrior_model, &mut trx).await
        .map_err(|err| {
            eprintln!("[ERROR][replace_protection] Failed to update warrior {}:\n{err}", warrior.uuid());
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    println!("Updated warrior body");
    let inventories_repo = PlayersInventoriesRepository::new(state.db_pool());
    let inventory_schema = UpdatePlayerInventorySchema::new(
        player.inventory().gold(),
        protections_to_store,
        vec![inventory_slot]
    );
    inventories_repo.update_trx(player.inventory().uuid(), &inventory_schema, &mut trx).await
        .map_err(|err| {
            eprintln!("[ERROR][replace_protection] Failed to update player inventory {}:\n{err:?}", player.inventory().uuid());
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    println!("Updated player inventory");

    commit_transaction("replace_protection", trx).await?;

    Ok(Json(json!(())))
}

fn take_protection_from_player(player: &mut Player, inventory_slot: &Uuid) -> Option<Protection> {
    let new_protection = player.inventory_mut().remove_item(inventory_slot);
    if let None = new_protection {
        eprintln!(
            "[WARN] Item {} not found for player {}",
            inventory_slot,
            player.uuid(),
        );
        return None;
    }
    let new_protection = Protection::try_from(new_protection.unwrap());
    if let Err(e) = new_protection {
        eprintln!(
            "[WARN] Item {} couldn't be converted to a protection:\n{e}",
            inventory_slot,
        );
        return None;
    }
    Some(new_protection.unwrap())
}
