use shared::tournament::Tournament;
use sqlx::{FromRow, MySql, Pool, QueryBuilder, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryCreate, RepositoryError, RepositoryList, RepositoryRead, RepositoryUpdate, sql_repository::{RepositoryCreateTrx, RepositoryReadTrx, RepositoryUpdateTrx, tournaments_warriors::TournamentsWarriorsRepository}
};

use super::{
    CreateTournamentSchema,
    TournamentFinalModel,
    TournamentModel,
    UpdateTournamentSchema
};

pub struct TournamentSearchParams {
    pub already_started: bool
}

pub struct TournamentsRepository<'a> {
    db_pool: &'a Pool<MySql>
}
impl<'a> TournamentsRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }
}
impl<'a> RepositoryCreate<Tournament, CreateTournamentSchema> for TournamentsRepository<'a> {
    async fn create(&self, item: &CreateTournamentSchema) -> Result<Tournament, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        let model= self.create_trx(item, &mut trx).await?;
        let created_tournament = Tournament::try_from(model)?;
        
        trx.commit().await?;
        Ok(created_tournament)
    }
}
impl<'a> RepositoryRead<Tournament> for TournamentsRepository<'a> {
    async fn read(&self, uuid: &Uuid) -> Result<Tournament, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        let tournament = self.read_trx(uuid, &mut trx).await?;
        let tournament = Tournament::try_from(tournament)?;

        trx.commit().await?;

        Ok(tournament)
    }
}
impl<'a> RepositoryList<Tournament, TournamentSearchParams> for TournamentsRepository<'a> {
    async fn list(&self, params: &TournamentSearchParams) -> Result<Vec<Tournament>, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;
        let mut query_builder: QueryBuilder<MySql> = QueryBuilder::new("SELECT * FROM tournaments WHERE");
        if params.already_started {
            query_builder.push(" started_at IS NOT NULL");
        } else {
            query_builder.push(" started_at IS NULL");
        }
        let tournaments = query_builder.build()
            .try_map(|row| { TournamentModel::from_row(&row)})
            .fetch_all(self.db_pool)
            .await?;

        let mut result = vec![];
        for tournament in tournaments {
            let tournament_uuid = Uuid::parse_str(&tournament.uuid);
            if let Err(_) = tournament_uuid {
                eprintln!("[WARN] Found tournament with invalid uuid: {}", tournament.uuid);
                continue;
            }
            let tournament_uuid = tournament_uuid?;
            let tournaments_warriors_repo = TournamentsWarriorsRepository::new(self.db_pool);
            let contestants = tournaments_warriors_repo.list_contestants(&tournament_uuid, &mut trx).await?;
            let tournament = TournamentFinalModel::new(tournament, contestants);
            let tournament = Tournament::try_from(tournament)?;

            result.push(tournament);
        }

        trx.commit().await?;

        Ok(result)
    }
}
impl<'a> RepositoryUpdate<Tournament, UpdateTournamentSchema> for TournamentsRepository<'a> {
    async fn update(&self, uuid: &Uuid, item: &UpdateTournamentSchema) -> Result<Tournament, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        self.update_trx(uuid, item, &mut trx).await?;

        let updated_tournament = self.read_trx(uuid, &mut trx).await?;
        let updated_tournament = Tournament::try_from(updated_tournament)?;

        trx.commit().await?;

        Ok(updated_tournament)
    }
    
}

impl<'a> RepositoryCreateTrx<TournamentFinalModel, CreateTournamentSchema> for TournamentsRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreateTournamentSchema, trx: &mut Transaction<'b, MySql>) -> Result<TournamentFinalModel, RepositoryError> {
        sqlx::query!(
            "INSERT INTO tournaments (uuid, name, max_contestants) VALUES (?, ?, ?)",
            item.uuid.to_string(),
            item.name,
            item.max_contestants
        ).execute(&mut **trx).await?;

        self.read_trx(&item.uuid, trx).await
    }
}

impl<'a> RepositoryReadTrx<TournamentFinalModel> for TournamentsRepository<'a> {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<TournamentFinalModel, RepositoryError> {
        let model = sqlx::query_as!(
            TournamentModel,
            "SELECT * FROM tournaments WHERE uuid = ?",
            uuid.to_string(),
        ).fetch_one(&mut **trx).await?;

        let tournaments_warriors_repo = TournamentsWarriorsRepository::new(&self.db_pool);
        let contestants = tournaments_warriors_repo.list_contestants(uuid, trx).await?;
        let tournament = TournamentFinalModel::new(model, contestants);

        Ok(tournament)
    }
}

impl<'a> RepositoryUpdateTrx<TournamentFinalModel, UpdateTournamentSchema> for TournamentsRepository<'a> {
    async fn update_trx<'b>(&self, uuid: &Uuid, item: &UpdateTournamentSchema, trx: &mut Transaction<'b, MySql>) -> Result<TournamentFinalModel, RepositoryError> {
        sqlx::query!(
            "UPDATE tournaments SET started_at = ? WHERE uuid = ?",
            item.started_at,
            uuid.to_string(),
        ).execute(&mut **trx).await?;

        self.read_trx(uuid, trx).await
    }
}