use shared::{
    inventory::{GoldValue, HasInventory, HasMutableInventory, Item, MutableItemsMap}, player::Player,
};
use uuid::Uuid;

use crate::shop::ShopManager;

use super::PlayerAPIError;

pub async fn buy_item(shop_manager: &ShopManager<'_>, player: &mut Player, slot_uuid: &Uuid) -> Result<Option<Item>, PlayerAPIError> {
    let mut shop = shop_manager.read_shop().await?;
    match shop.inventory_mut().remove_item(slot_uuid) {
        None => Ok(None),
        Some(item) => if player.inventory().gold() < item.gold_value() {
            Ok(None)
        } else {
            panic!("Not implemented")
            // player.inventory_mut().remove_gold(item.gold_value());
            // player.inventory_mut().add_item(item.clone());
            // let repo = PlayerRepository::build()?;
            // repo.update(player.uuid(), &player)?;
            // Ok(Some(item))
        }
    }
}
