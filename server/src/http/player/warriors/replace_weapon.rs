use std::sync::Arc;

use axum::{Extension, Json, extract::State, http::StatusCode};
use serde_json::{json, Value};
use uuid::Uuid;

use shared::equipment::weapon::{CanCarryWeapon, OptionalMutableWeapon, Weapon};
use shared::inventory::{Inventory, Item, MutableItemsMap};
use shared::player::Player;
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;

use crate::{
	http::app::AppState, player::inventory::ReadPlayerInventoryUsecase, repository::sql_repository::{
			RepositoryUpdateTrx,
			players_inventories::{CreatePlayerInventorySlotSchema, PlayersInventoriesRepository, UpdatePlayerInventorySchema},
			warriors::{UpdateWarriorSchema, WarriorsRepository}
		},
};

pub async fn replace_weapon(
	State(state): State<Arc<AppState>>,
	Extension(player): Extension<Player>,
	Extension(mut warrior): Extension<Warrior>,
	Json(inventory_slot): Json<Uuid>,
) -> Result<Json<Value>, StatusCode> {
	let mut trx = state.db_pool().begin().await.map_err(|err| {
		eprintln!("[ERROR][replace_weapon] Failed to start transaction:\n{err:?}");
		StatusCode::INTERNAL_SERVER_ERROR
	})?;

	let inventory_repo = PlayersInventoriesRepository::new(state.db_pool());
	let read_inventory_usecase = ReadPlayerInventoryUsecase::new(&inventory_repo, &mut trx);
	let mut inventory = read_inventory_usecase.exec(player.uuid()).await.map_err(|err| {
		eprintln!("[ERROR][replace_weapon] {err}");
		StatusCode::INTERNAL_SERVER_ERROR
	})?;

	let new_weapon = take_weapon(&mut inventory, &inventory_slot);
	if let None = new_weapon { return Err(StatusCode::NOT_FOUND); }
	let new_weapon = new_weapon.unwrap();
	if !warrior.can_carry_weapon(&new_weapon) {
		return Err(StatusCode::NOT_ACCEPTABLE);
	}

	let mut items_to_create = vec![];
	if let Some(old_weapon) = warrior.replace_weapon(new_weapon) {
		items_to_create.push(CreatePlayerInventorySlotSchema::from_item(inventory.uuid(), &Item::Weapon(old_weapon)));
	}
	let update_inventory_schema = UpdatePlayerInventorySchema::new(
		inventory.gold(),
		items_to_create,
		vec![inventory_slot]
	);
	if let Err(err) = inventory_repo.update_trx(inventory.uuid(), &update_inventory_schema, &mut trx).await {
		eprintln!("{err:?}");
		return Err(StatusCode::INTERNAL_SERVER_ERROR);
	}

	let warrior_repo = WarriorsRepository::new(state.db_pool());
	let warrior_uuid = warrior.uuid().clone();
	let update_warrior_schema = UpdateWarriorSchema::from(&warrior);
	if let Err(err) = warrior_repo.update_trx(&warrior_uuid, &update_warrior_schema, &mut trx).await {
		eprintln!("{err:?}");
		return Err(StatusCode::INTERNAL_SERVER_ERROR);
	}

	trx.commit().await.map_err(|err| {
		eprintln!("[ERROR][replace_weapon] Failed to commit transaction:\n{err:?}");
		StatusCode::INTERNAL_SERVER_ERROR
	})?;

	Ok(Json(json!(())))
}

fn take_weapon(inventory: &mut Inventory, slot: &Uuid) -> Option<Weapon> {
	let item = inventory.remove_item(slot);
	if let None = item {
		eprintln!(
			"[WARN] Item {} not found in inventory {}",
			slot,
			inventory.uuid(),
		);
		return None;
	}
	let new_weapon = Weapon::try_from(item.unwrap());
	if let Err(e) = new_weapon {
		eprintln!(
			"[WARN] Item {} couldn't be converted to a weapon:\n{e}",
			slot,
		);
		return None;
	}
	Some(new_weapon.unwrap())
}