use std::error::Error;
use std::fmt::Display;
use std::io;
use std::fs;
use std::path::PathBuf;

use shared::tournament::Tournament;
use shared::unique_entity::UniqueEntity;
use sqlx::MySql;
use sqlx::Transaction;
use uuid::Uuid;

use crate::repository::RepositoryError;
use crate::repository::sql_repository::RepositoryCreateTrx;
use crate::repository::sql_repository::players_replays::CreatePlayerReplaySchema;
use crate::repository::sql_repository::players_replays::PlayersReplaysRepository;
use crate::repository::sql_repository::tournaments_replays::CreateTournamentReplaySchema;
use crate::repository::sql_repository::tournaments_replays::TournamentsReplaysRepository;

use super::manager::REPLAY_ROOT_DIR;

pub struct TournamentReplayBuilder {
    replay_uuid: Uuid,
    path: PathBuf,
}

impl TournamentReplayBuilder {
    pub fn build() -> Result<Self, TournamentReplayBuilderError> {
        let replay_uuid = Uuid::new_v4();
        let mut path = PathBuf::from(REPLAY_ROOT_DIR);
        path.push(replay_uuid.to_string());
        fs::create_dir_all(&path)?;
        Ok(Self {
            replay_uuid,
            path,
        })
    }

    pub async fn write_tournament_init_state<'a>(&self, tournament: &Tournament, trx: &mut Transaction<'a, MySql>) -> Result<(), TournamentReplayBuilderError> {
        let tournaments_replays_repo = TournamentsReplaysRepository::new();
        tournaments_replays_repo
            .create_trx(
                &CreateTournamentReplaySchema::new(self.replay_uuid.clone(), tournament.uuid().clone()),
                trx,
            )
            .await?;

        let players_uuids: Vec<&Uuid> = tournament.contestants().keys().collect();
        let players_replay_repository = PlayersReplaysRepository::new();
        for player_uuid in players_uuids {
            let schema = CreatePlayerReplaySchema::new(self.replay_uuid.clone(), player_uuid.clone());
            players_replay_repository.create_trx(&schema, trx).await?;
        }

        let mut path = self.path.clone();
        path.push("initial_state.replay");
        let serialized_tournament = serde_json::to_string(tournament)?;
        fs::write(&path, serialized_tournament)?;
        Ok(())
    }

    pub fn replay_uuid(&self) -> &Uuid {
        &self.replay_uuid
    }
}

#[derive(Debug)]
pub struct TournamentReplayBuilderError {
    message: String,
}

impl TournamentReplayBuilderError {
    fn new(message: String) -> Self {
        Self { message: format!("Tournament Replay Build Error\n{message}") }
    }
}

impl Display for TournamentReplayBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for TournamentReplayBuilderError {}

impl From<io::Error> for TournamentReplayBuilderError {
    fn from(value: io::Error) -> Self {
        Self::new(format!("io::Error:\n{value}"))
    }
}

impl From<serde_json::Error> for TournamentReplayBuilderError {
    fn from(value: serde_json::Error) -> Self {
        Self::new(format!("serde_json::Error:\n{value}"))
    }
}

impl From<RepositoryError> for TournamentReplayBuilderError {
    fn from(value: RepositoryError) -> Self {
        Self::new(format!("RepositoryError:\n{value}"))
    }
}