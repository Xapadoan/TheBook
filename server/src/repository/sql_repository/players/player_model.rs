use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use shared::{inventory::Inventory, player::Player, unique_entity::UniqueEntity, warrior::Warrior};
use sqlx::FromRow;
use uuid::Uuid;

use crate::repository::{sql_repository::{players_inventories::{PlayerInventoryFinalModel, PlayerInventoryModelError}, warriors::WarriorFinalModel}, RepositoryError};

#[derive(Debug, Serialize, Deserialize,  FromRow)]
pub struct PlayerModel {
    pub uuid: String,
    pub username: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}
pub struct PlayerFinalModel {
    pub player_model: PlayerModel,
    pub warriors_models: Vec<WarriorFinalModel>,
    pub inventory_model: PlayerInventoryFinalModel,
}
impl PlayerFinalModel {
    pub fn new(
        player_model: PlayerModel,
        warriors_models: Vec<WarriorFinalModel>,
        inventory_model: PlayerInventoryFinalModel,
    ) -> Self {
        Self {
            player_model,
            warriors_models,
            inventory_model,
        }
    }
}
impl TryFrom<PlayerFinalModel> for Player {
    type Error = PlayerModelError;

    fn try_from(value: PlayerFinalModel) -> Result<Self, Self::Error> {
        let warriors: Result<Vec<Warrior>, uuid::Error> = value.warriors_models
            .into_iter()
            .map(|model| Warrior::try_from(model) )
            .collect();
        let inventory = Inventory::try_from(value.inventory_model)?;
        let player = Self::new(
            Uuid::parse_str(&value.player_model.uuid)?,
            value.player_model.username.clone(),
            value.player_model.username,
            warriors?.iter().map(|w| { w.uuid().clone() }).collect(),
            inventory,
        );

        Ok(player)
    }
}

#[derive(Debug)]
pub enum PlayerModelError {
    InventoryError(PlayerInventoryModelError),
    UuidError(uuid::Error),
}
impl Display for PlayerModelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InventoryError(e) => write!(f, "Inventory Error: {e}"),
            Self::UuidError(e) => write!(f, "Uuid Error: {e}")
        }
    }
}
impl From<uuid::Error> for PlayerModelError {
    fn from(value: uuid::Error) -> Self {
        Self::UuidError(value)
    }
}
impl From<PlayerInventoryModelError> for PlayerModelError {
    fn from(value: PlayerInventoryModelError) -> Self {
        Self::InventoryError(value)
    }
}
impl From<PlayerModelError> for RepositoryError {
    fn from(value: PlayerModelError) -> Self {
        RepositoryError::new(format!("Player Model Error: {:?}", value))
    }
}
