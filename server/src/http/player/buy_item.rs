use std::sync::Arc;

use axum::{extract::{Path, State}, http::StatusCode, Extension, Json};
use serde_json::{json, Value};

use shared::{equipment::{protection::Protection, weapon::Weapon}, inventory::{GoldValue, HasInventory, HasMutableInventory, Item, MutableItemsMap}};
use shared::player::Player;
use shared::unique_entity::UniqueEntity;

use crate::http::app::AppState;
use crate::repository::{
    sql_repository::{
        RepositoryCreateTrx,
        RepositoryUpdateTrx,
        players_inventories::{CreatePlayerInventorySlotSchema, PlayersInventoriesRepository, UpdatePlayerInventorySchema},
        protections::{CreateProtectionSchema, ProtectionsRepository}, weapons::{CreateWeaponSchema, WeaponsRepository}
    }
};
use crate::shop::ShopManager;

#[axum::debug_handler]
pub async fn buy_item(
    Extension(player): Extension<Player>,
    Path(slot_uuid): Path<uuid::Uuid>,
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = state.db_pool().begin().await.map_err(|err| {
        eprintln!("[ERROR][buy_item] Failed to begin transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let manager = ShopManager::new();
    let shop = manager.read_shop(&mut trx).await;
    if let Err(err) = shop {
        eprintln!("[Error][buy_item] Failed to read shop:\n{err:?}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let mut shop = shop.unwrap();

    let item = shop.inventory_mut().remove_item(&slot_uuid);
    if let None = item {
        return Err(StatusCode::NOT_FOUND);
    }
    let item = item.unwrap();
    if player.inventory().gold() < item.gold_value() {
        // TODO: Should return OK with { success: false } body, or Result
        return Err(StatusCode::NOT_FOUND);
    }

    let created_item = match &item {
        Item::Weapon(w) => {
            let weapons_repo = WeaponsRepository::new(state.db_pool());
            let model = weapons_repo.create_trx(&CreateWeaponSchema::from(w), &mut trx).await
                .map_err(|err| {
                    eprintln!("[ERROR][buy_item] Failed to create weapon:\n{err:?}");
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;
            let created_weapon = Weapon::try_from(model).map_err(|err| {
                eprintln!("[ERROR][buy_item] Failed to convert weapon model:\n{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            Item::Weapon(created_weapon)
        },
        Item::Protection(p) => {
            let protection_repo = ProtectionsRepository::new();
            let model = protection_repo.create_trx(&CreateProtectionSchema::from(p), &mut trx).await
                .map_err(|err| {
                    eprintln!("[ERROR][buy_item] Failed to create protection:\n{err:?}");
                    StatusCode::INTERNAL_SERVER_ERROR
                })?;
            let created_protection = Protection::try_from(model).map_err(|err| {
                eprintln!("[ERROR][buy_item] Failed to convert protection model:\n{err:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
            Item::Protection(created_protection)
        },
    };

    let inventory_model = UpdatePlayerInventorySchema::new(
        player.inventory().gold() - item.gold_value(),
        vec![CreatePlayerInventorySlotSchema::from_item(
            player.inventory().uuid(),
            &created_item,
        )],
        vec![]
    );
    let inventory_repo = PlayersInventoriesRepository::new(state.db_pool());
    if let Err(err) = inventory_repo.update_trx(player.inventory().uuid(), &inventory_model, &mut trx).await {
        eprintln!("[ERROR][buy_item] Failed to update player inventory {}:\n{err:?}", player.inventory().uuid());
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    trx.commit().await.map_err(|err| {
        eprintln!("[ERROR][buy_item] Failed to commit transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(json!(item)))
}
