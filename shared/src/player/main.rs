use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::unique_entity::UniqueEntity;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Player {
    uuid: Uuid,
    username: String,
    display_name: String,
}

impl Player {
    pub fn username(&self) -> &str {
        &self.username
    }
    pub fn display_name(&self) -> &str {
        &self.display_name
    }
    pub fn new(
        uuid: Uuid,
        username: String,
        display_name: String,
    ) -> Self {
        Self {
            uuid,
            username,
            display_name,
        }
    }
}

impl UniqueEntity for Player {
    fn uuid(&self) -> &Uuid {
        &self.uuid
    }
}
