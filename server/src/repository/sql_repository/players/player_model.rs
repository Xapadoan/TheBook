use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use shared::player::Player;
use sqlx::FromRow;
use uuid::Uuid;

use crate::repository::{sql_repository::players_inventories::PlayerInventoryModelError, RepositoryError};

#[derive(Debug, Serialize, Deserialize,  FromRow)]
pub struct PlayerModel {
    pub uuid: String,
    pub username: String,
    #[serde(rename = "createdAt")]
    pub created_at: DateTime<Utc>,
    #[serde(rename = "updatedAt")]
    pub updated_at: DateTime<Utc>,
}
impl TryFrom<PlayerModel> for Player {
    type Error = PlayerModelError;

    fn try_from(value: PlayerModel) -> Result<Self, Self::Error> {
        let player = Self::new(
            Uuid::parse_str(&value.uuid)?,
            value.username.clone(),
            value.username,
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
