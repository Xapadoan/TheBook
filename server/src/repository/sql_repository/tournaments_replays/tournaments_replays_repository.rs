use sqlx::{MySql, Transaction, query};
use uuid::Uuid;

use crate::repository::{RepositoryError, sql_repository::{RepositoryCreateTrx, RepositoryReadTrx, tournaments_replays::{CreateTournamentReplaySchema, TournamentReplayModel}}};

pub struct TournamentsReplaysRepository;

impl TournamentsReplaysRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl RepositoryReadTrx<TournamentReplayModel> for TournamentsReplaysRepository {
    async fn read_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<TournamentReplayModel, RepositoryError> {
        let replay = sqlx::query_as!(
            TournamentReplayModel,
            "SELECT * FROM tournaments_replays WHERE uuid = ?",
            uuid.to_string()
        ).fetch_one(&mut **trx).await?;

        // Return the full replay ?

        Ok(replay)
    }
}

impl RepositoryCreateTrx<TournamentReplayModel, CreateTournamentReplaySchema> for TournamentsReplaysRepository {
    async fn create_trx<'a>(&self, item: &CreateTournamentReplaySchema, trx: &mut Transaction<'a, MySql>) -> Result<TournamentReplayModel, RepositoryError> {
        sqlx::query!(
            "INSERT INTO tournaments_replays (uuid, tournament_uuid) VALUES (?, ?)",
            item.uuid.to_string(),
            item.tournament_uuid.to_string(),
        ).execute(&mut **trx).await?;

        Ok(TournamentReplayModel {
            uuid: item.uuid.to_string(),
            tournament_uuid: item.tournament_uuid.to_string()
        })
    }
}