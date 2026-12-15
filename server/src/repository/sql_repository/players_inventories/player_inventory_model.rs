use std::{collections::HashMap, fmt::Display};

use shared::inventory::{Inventory, InventoryError, InventoryErrorKind, Item, MutableItemsMap};
use uuid::Uuid;

use crate::repository::sql_repository::{protections::ProtectionModel, weapons::WeaponModel};


#[derive(Debug)]
pub struct PlayerInventoryModel {
    pub uuid: String,
    pub player_uuid: String,
    pub gold: u32,
}
impl TryFrom<PlayerInventoryModel> for Inventory {
    type Error = uuid::Error;

    fn try_from(value: PlayerInventoryModel) -> Result<Self, Self::Error> {
        let uuid = Uuid::parse_str(&value.uuid)?;
        Ok(Inventory::new(uuid, value.gold, HashMap::new()))
    }
}

#[derive(Debug)]
pub struct PlayerInventorySlotModel {
    pub uuid: String,
    pub inventory_uuid: String,
    pub weapon_uuid: Option<String>,
    pub protection_uuid: Option<String>,
}

#[derive(Debug)]
pub struct PlayerInventoryJoinedSlotModel {
    pub gold: u32,
    pub weapon_uuid: Option<String>,
    pub protection_uuid: Option<String>,
}

#[derive(Debug)]
pub struct PlayerInventorySlotFinalModel {
    pub uuid: String,
    pub inventory_uuid: String,
    pub weapon_model: Option<WeaponModel>,
    pub protection_model: Option<ProtectionModel>
}
impl PlayerInventorySlotFinalModel {
    pub fn new(
        uuid: String,
        inventory_uuid: String,
        weapon_model: Option<WeaponModel>,
        protection_model: Option<ProtectionModel>
    ) -> Self {
        Self {
            uuid,
            inventory_uuid,
            weapon_model,
            protection_model,
        }
    }
}
impl TryFrom<PlayerInventorySlotFinalModel> for Item {
    type Error = PlayerInventoryModelError;

    fn try_from(value: PlayerInventorySlotFinalModel) -> Result<Self, Self::Error> {
        if let Some(weapon_model) = value.weapon_model {
            match Item::try_from(weapon_model) {
                Err(e) => Err(PlayerInventoryModelError::UuidError(e)),
                Ok(i) => Ok(i),
            }
        } else if let Some(protection_model) = value.protection_model {
            match Item::try_from(protection_model) {
                Err(e) => Err(PlayerInventoryModelError::UuidError(e)),
                Ok(i) => Ok(i),
            }
        } else {
            Err(PlayerInventoryModelError::InventorySlotError(InventoryError::new(&InventoryErrorKind::NotAnItem, value)))
        }
    }
}

#[derive(Debug)]
pub struct PlayerInventoryFinalModel {
    pub uuid: String,
    pub player_uuid: String,
    pub gold: u32,
    pub slots_models: Vec<PlayerInventorySlotFinalModel>,
}
impl PlayerInventoryFinalModel {
    pub fn new(
        uuid: String,
        player_uuid: String,
        gold: u32,
        slots_models: Vec<PlayerInventorySlotFinalModel>
    ) -> Self {
        Self {
            uuid,
            player_uuid,
            gold,
            slots_models,
        }
    }
}
impl TryFrom<PlayerInventoryFinalModel> for Inventory {
    type Error = PlayerInventoryModelError;

    fn try_from(value: PlayerInventoryFinalModel) -> Result<Self, Self::Error> {
        let uuid = Uuid::parse_str(&value.uuid)?;
        let mut inventory = Inventory::new(uuid, value.gold, HashMap::new());
        value.slots_models
            .into_iter()
            .filter_map(|slot| {
                let uuid = Uuid::parse_str(&slot.uuid);
                if let Err(err) = uuid {
                    eprintln!("[ERROR]: {err:?}");
                    return None;
                }
                match Item::try_from(slot) {
                    Ok(i) => Some((uuid.unwrap(), i)),
                    _ => None
                }
            })
            .for_each(|(uuid, item)| {
                inventory.add_item(uuid.clone(), item);
            });

        Ok(inventory)

    }
}

#[derive(Debug)]
pub enum PlayerInventoryModelError {
    InventorySlotError(InventoryError<PlayerInventorySlotFinalModel>),
    UuidError(uuid::Error),
}
impl Display for PlayerInventoryModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InventorySlotError(e) =>
                write!(f, "Inventory Slot Model Error:\n{e}"),
            Self::UuidError(e) => write!(f, "Uuid Error:\n{e}")
        }
    }
}
impl From<uuid::Error> for PlayerInventoryModelError {
    fn from(value: uuid::Error) -> Self {
        Self::UuidError(value)
    }
}
impl From<InventoryError<PlayerInventorySlotFinalModel>> for PlayerInventoryModelError {
    fn from(value: InventoryError<PlayerInventorySlotFinalModel>) -> Self {
        Self::InventorySlotError(value)
    }
}
