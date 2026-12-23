use sqlx::{MySql, QueryBuilder, Row, Transaction};
use uuid::Uuid;

use crate::repository::RepositoryError;
use crate::repository::sql_repository::{RepositoryCreateTrx, RepositorySearchTrx, RepositoryUpdateTrx};
use crate::repository::sql_repository::{RepositoryReadTrx, players_replays::player_replay_model::PlayerReplayModel};

use super::{CreatePlayerReplaySchema, UpdatePlayerReplaySchema, PlayersReplaysSearchParams};

pub struct PlayersReplaysRepository;

impl PlayersReplaysRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl RepositoryReadTrx<PlayerReplayModel> for PlayersReplaysRepository {
    async fn read_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<PlayerReplayModel, RepositoryError> {
        let model = sqlx::query_as!(
            PlayerReplayModel,
            "SELECT * FROM players_replays WHERE uuid = ?",
            uuid.to_string()
        ).fetch_one(&mut **trx)
            .await?;

        Ok(model)
    }
}

impl RepositoryCreateTrx<PlayerReplayModel, CreatePlayerReplaySchema> for PlayersReplaysRepository {
    async fn create_trx<'a>(&self, item: &CreatePlayerReplaySchema, trx: &mut Transaction<'a, MySql>) -> Result<PlayerReplayModel, RepositoryError> {
        sqlx::query!(
            "INSERT INTO players_replays (uuid, replay_uuid, player_uuid) VALUES (?, ?, ?)",
            &item.uuid.to_string(),
            &&item.replay_uuid.to_string(),
            &&item.player_uuid.to_string(),
        ).execute(&mut **trx)
        .await?;

        self.read_trx(&item.uuid, trx).await
    }
}

impl RepositoryUpdateTrx<PlayerReplayModel, UpdatePlayerReplaySchema> for PlayersReplaysRepository {
    async fn update_trx<'a>(&self, uuid: &Uuid, item: &UpdatePlayerReplaySchema, trx: &mut Transaction<'a, MySql>) -> Result<PlayerReplayModel, RepositoryError> {
        sqlx::query!(
            "UPDATE players_replays SET last_seen_at = ? WHERE uuid = ?",
            &item.last_seen_at,
            &uuid.to_string(),
        ).execute(&mut **trx).await?;

        self.read_trx(uuid, trx).await
    }
}

impl RepositorySearchTrx<PlayersReplaysSearchParams> for PlayersReplaysRepository {
    async fn search_trx<'a>(&self, search_params: &PlayersReplaysSearchParams, trx: &mut Transaction<'a, MySql>) -> Result<Vec<Uuid>, RepositoryError> {
        if !search_params.has_filters() {
            eprintln!("[WARN][PlayersRepository.search_trx] Called with no filters");
            return Ok(vec![])
        }

        let mut query: QueryBuilder<MySql> = QueryBuilder::new("SELECT (uuid) FROM players_replays WHERE");
        if let Some(uuids) = search_params.player_uuids.as_ref() {
            if uuids.len() > 0 {
                query.push(" player_uuid IN (");
                let mut separated = query.separated(", ");
                for uuid in uuids.iter() {
                    separated.push_bind(uuid.to_string());
                }
                separated.push_unseparated(")");
            }
        }
        if let Some(uuids) = search_params.replay_uuids.as_ref() {
            if uuids.len() > 0 {
                query.push(" AND replay_uuid IN (");
                let mut separated = query.separated(", ");
                for uuid in uuids.iter() {
                    separated.push_bind(uuid.to_string());
                }
                separated.push_unseparated(")");
            }
        }
        if let Some(already_seen) = search_params.already_seen {
            query.push(" AND last_seen_at IS");
            if already_seen {
                query.push(" NOT NULL");
            } else {
                query.push(" NULL");
            }
        }

        let uuids: Vec<Uuid> = query.build()
            .try_map(|row| {
                let u: String = row.try_get("uuid")?;
                let uuid = Uuid::parse_str(&u)
                    .map_err(|e| { sqlx::Error::ColumnDecode { index: "uuid".to_string(), source: Box::new(e) } })?;
                return Ok(uuid);
            })
            .fetch_all(&mut **trx)
            .await?;

        Ok(uuids)
    }
}