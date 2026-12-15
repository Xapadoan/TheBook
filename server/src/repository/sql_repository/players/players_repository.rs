use shared::player::Player;
use sqlx::{MySql, Pool, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryError, sql_repository::{
        RepositoryReadTrx, players_inventories::{CreatePlayerInventorySchema, PlayerInventoriesSearchParams, PlayersInventoriesRepository}, trx_repository::{RepositoryCreateTrx, RepositoryDeleteTrx, RepositorySearchTrx}, warriors::{WarriorsRepository, WarriorsSearchParams}
    }
};

use super::{CreatePlayerSchema, PlayerFinalModel, PlayerModel};

pub struct PlayersRepository<'a> {
    db_pool: &'a Pool<MySql>,
}
impl<'a> PlayersRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }
}
impl<'a> RepositoryCreateTrx<Player, CreatePlayerSchema> for PlayersRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreatePlayerSchema, trx: &mut Transaction<'b, MySql>) -> Result<Player, RepositoryError> {
        eprintln!("[DEBUG][PlayersRepository.create] Begin Transaction");
        sqlx::query!(
            "INSERT INTO players (uuid, username) VALUES (?, ?)",
            item.uuid.to_string(),
            &item.username
        )
            .execute(&mut **trx)
            .await?;
        eprintln!("[DEBUG][PlayersRepository.create] Created Player: {}", item.uuid);

        let warrior_repo = WarriorsRepository::new(self.db_pool);
        let mut i = 0;
        while i < 8 {
            warrior_repo.create_random_trx(&item.uuid, trx).await?;
            i += 1;
        }
        eprintln!("[DEBUG][PlayersRepository.create] Created weapons for player {}", item.uuid);

        let inventory_repo = PlayersInventoriesRepository::new(&self.db_pool);
        let inventory_schema = CreatePlayerInventorySchema::new(&item.uuid.to_string());
        inventory_repo.create_trx(&inventory_schema, trx).await?;
        eprintln!("[DEBUG][PlayersRepository.create] Inventory {} created for user {}", inventory_schema.uuid, &item.uuid);

        eprintln!("[DEBUG][PlayersRepository.create] Transaction committed");

        let created_player = self.read_trx(&item.uuid, trx).await?;
        let player = Player::try_from(created_player)?;
        Ok(player)
    }
}

impl<'a> RepositoryReadTrx<PlayerFinalModel> for PlayersRepository<'a> {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<PlayerFinalModel, RepositoryError> {
        let player = sqlx::query_as!(
            PlayerModel,
            "SELECT * FROM players WHERE uuid = ?",
            uuid.to_string(),
        ).fetch_one(&mut **trx).await?;
        eprintln!("[DEBUG][PlayersRepository.read] Found player model {}", player.uuid);

        let warriors_repo = WarriorsRepository::new(self.db_pool);
        let warriors_uuids = warriors_repo.search_trx(&WarriorsSearchParams { player_uuids: vec![uuid.clone()] }, trx).await?;
        eprintln!("[DEBUG][PlayersRepository.read] Found warriors models for player {}", player.uuid);

        let mut warriors_models = vec![];
        for warrior_uuid in warriors_uuids.into_iter() {
            let warrior = warriors_repo.read_trx(&warrior_uuid, trx).await?;
            warriors_models.push(warrior);
        }
        eprintln!("[DEBUG][PlayersRepository.read] Converted warriors models into usable ones for player: {}", player.uuid);

        let inventory_repo = PlayersInventoriesRepository::new(self.db_pool);
        let inventory_uuid = inventory_repo.search_trx(&PlayerInventoriesSearchParams { player_uuids: vec![uuid.clone()] }, trx).await?;
        if inventory_uuid.is_empty() {
            return Err(RepositoryError::new(format!("Inventory not found for player {uuid}")));
        }
        let inventory_model = inventory_repo.read_trx(&inventory_uuid[0], trx).await?;
        eprintln!("[DEBUG][PlayersRepository.read] Found inventory model for player {}", player.uuid);

        let player = PlayerFinalModel::new(
            player,
            warriors_models,
            inventory_model,
        );
        Ok(player)
    }
}

impl<'a> RepositoryDeleteTrx for PlayersRepository<'a> {
    async fn delete_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<(), RepositoryError> {
        sqlx::query!(
            "DELETE FROM players WHERE uuid = ?",
            &uuid.to_string(),
        )
            .execute(&mut **trx)
            .await?;

        Ok(())
    }
}
