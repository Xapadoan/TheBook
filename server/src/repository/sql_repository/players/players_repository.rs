use shared::player::Player;
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryError, sql_repository::{RepositoryReadTrx, trx_repository::{RepositoryCreateTrx, RepositoryDeleteTrx}}
};

use super::{CreatePlayerSchema, PlayerModel};

pub struct PlayersRepository;
impl PlayersRepository {
    pub fn new() -> Self {
        Self {}
    }
}
impl RepositoryCreateTrx<Player, CreatePlayerSchema> for PlayersRepository {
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

        let created_player = self.read_trx(&item.uuid, trx).await?;
        let player = Player::try_from(created_player)?;
        Ok(player)
    }
}

impl RepositoryReadTrx<PlayerModel> for PlayersRepository {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<PlayerModel, RepositoryError> {
        let player = sqlx::query_as!(
            PlayerModel,
            "SELECT * FROM players WHERE uuid = ?",
            uuid.to_string(),
        ).fetch_one(&mut **trx).await?;
        eprintln!("[DEBUG][PlayersRepository.read] Found player model {}", player.uuid);

        Ok(player)
    }
}

impl RepositoryDeleteTrx for PlayersRepository {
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
