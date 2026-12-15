use std::collections::HashMap;

use shared::{
    equipment::{protection::Protection, weapon::Weapon}, inventory::{Inventory, Item, MutableItemsMap}, shop::Shop, unique_entity::UniqueEntity,
};
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::repository::sql_repository::{
    protections::NewProtectionModel,
    weapons::NewWeaponModel,
};

use super::{ShopManagerError};

pub struct ShopManager;

/**
 * This is ok as long as there is only one shop having every items for sell.
 * If you want to create more shops with different inventories, make real inventories
 * like the ones on players
 */
impl ShopManager {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn read_shop<'a>(&self, trx: &mut Transaction<'a, MySql>) -> Result<Shop, ShopManagerError> {
        let all_weapons = sqlx::query_as!(
            NewWeaponModel,
            "SELECT * FROM new_weapons;",
        )
            .map(|model| { (model.uuid.clone(), Weapon::from(model)) })
            .fetch_all(&mut **trx)
            .await?;

        let all_protections = sqlx::query_as!(
            NewProtectionModel,
            "SELECT * FROM new_protections;",
        )
            .map(|model| { (model.uuid.clone(), Protection::from(model)) })
            .fetch_all(&mut **trx)
            .await?;

        let mut shop_inventory = Inventory::new(
            Uuid::new_v4(),
            0,
            HashMap::new(),
        );
        for (slot_uuid_str, protection) in all_protections.into_iter() {
            let slot_uuid = Uuid::parse_str(&slot_uuid_str)?;
            shop_inventory.add_item(slot_uuid, Item::Protection(protection));
        }
        for (slot_uuid_str, weapon) in all_weapons.into_iter() {
            let slot_uuid = Uuid::parse_str(&slot_uuid_str)?;
            shop_inventory.add_item(slot_uuid, Item::Weapon(weapon));
        }

        Ok(Shop::new(shop_inventory))
    }
}
