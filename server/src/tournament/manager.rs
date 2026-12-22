use std::error::Error;
use std::fmt::Display;

use shared::player::PlayerBuildError;
use shared::tournament::TournamentError;
use shared::{random::Random, tournament::Tournament};
use shared::unique_entity::UniqueEntity;
use uuid::Uuid;

use crate::replay::{FightReplayBuilderError, RoundReplayBuilderError, TournamentReplayBuilderError};
use crate::repository::sql_repository::players::PlayerModelError;
use crate::repository::sql_repository::players_inventories::PlayerInventoryModelError;
use crate::repository::sql_repository::tournaments::{CreateTournamentSchema, TournamentSearchParams};
use crate::repository::{RepositoryCreate, RepositoryError, RepositoryList, RepositoryRead};
use crate::tournament::fight::FightError;
use crate::warrior::ApplyPassiveHealingUsecaseError;

#[derive(Debug)]
pub struct TournamentManager<T>
where
    T: RepositoryCreate<Tournament, CreateTournamentSchema> +
        RepositoryRead<Tournament> +
        RepositoryList<Tournament, TournamentSearchParams>
{
    repo: T
}

impl<T> TournamentManager<T>
where
    T: RepositoryCreate<Tournament, CreateTournamentSchema> +
        RepositoryRead<Tournament> +
        RepositoryList<Tournament, TournamentSearchParams>
{
    pub fn new(repo: T) -> Self {
        Self { repo }
    }
    pub async fn get_tournament(&self, tournament_uuid: &Uuid) -> Result<Tournament, TournamentManagerError> {
        let tournament = self.repo.read(tournament_uuid).await?;
        Ok(tournament)
    }
    pub async fn is_tournament_available(&self, tournament_uuid: &Uuid) -> bool {
        let tournament = self.repo.read(tournament_uuid).await;
        if tournament.is_err() {
            return false
        }

        return !tournament.unwrap().is_full()
    }
    async fn get_available_tournament(&self) -> Result<Option<Tournament>, TournamentManagerError> {
        let all_tournaments = self.repo.list(&TournamentSearchParams { already_started: false }).await?;
        for tournament in all_tournaments {
            if !tournament.is_full() {
                eprintln!("[DEBUG] Found tournament: {}", tournament.uuid());
                return Ok(Some(tournament))
            }
        }
        eprintln!("[DEBUG] Found no tournaments");
        Ok(None)
    }
    async fn build_random(&self) -> Result<Tournament, TournamentManagerError> {
        println!("[DEBUG] Building random tournament");
        let tournament = Tournament::random();
        let tournament_schema = CreateTournamentSchema::from(tournament);
        let created_tournament = self.repo.create(&tournament_schema).await?;
        Ok(created_tournament)
    }
    pub async fn get_playable_tournament(&self) -> Result<Tournament, TournamentManagerError> {
        let available_tournament = self.get_available_tournament().await?;
        if available_tournament.is_some() {
            Ok(available_tournament.unwrap())
        } else {
            let new = self.build_random().await?;
            Ok(new)
        }
    }
}

#[derive(Debug)]
pub struct TournamentManagerError {
    message: String,
}

impl TournamentManagerError {
    pub fn new(message: &str) -> Self {
        Self { message: format!("Tournament Manager Error:\n{message}") }
    }
}

impl Display for TournamentManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for TournamentManagerError {}

impl From<RepositoryError> for TournamentManagerError {
    fn from(value: RepositoryError) -> Self {
        Self::new(&format!("Repository Error:\n{value}"))
    }
}

impl From<TournamentError> for TournamentManagerError {
    fn from(value: TournamentError) -> Self {
        Self::new(&format!("Tournament Error:\n{value}"))
    }
}

impl From<ApplyPassiveHealingUsecaseError> for TournamentManagerError {
    fn from(value: ApplyPassiveHealingUsecaseError) -> Self {
        Self::new(&format!("Failed to apply passive healing:\n{value}"))
    }
}

impl From<PlayerBuildError> for TournamentManagerError {
    fn from(value: PlayerBuildError) -> Self {
        Self::new(&format!("Bot Player Error:\n{value}"))
    }
}
impl From<PlayerInventoryModelError> for TournamentManagerError {
    fn from(value: PlayerInventoryModelError) -> Self {
        Self::new(&format!("Player Inventory Model Error:\n{value}"))
    }
}
impl From<RoundReplayBuilderError> for TournamentManagerError {
    fn from(value: RoundReplayBuilderError) -> Self {
        Self::new(&format!("Round Replay Builder Error:\n{value}"))
    }
}
impl From<FightReplayBuilderError> for TournamentManagerError {
    fn from(value: FightReplayBuilderError) -> Self {
        Self::new(&format!("Fight Replay Builder Error:\n{value}"))
    }
}
impl From<TournamentReplayBuilderError> for TournamentManagerError {
    fn from(value: TournamentReplayBuilderError) -> Self {
        Self::new(&format!("Tournament Replay Builder Error:\n{value}"))
    }
}
impl From<FightError> for TournamentManagerError {
    fn from(value: FightError) -> Self {
        Self::new(&format!("Fight Error:\n{value}"))
    }
}
impl From<PlayerModelError> for TournamentManagerError {
    fn from(value: PlayerModelError) -> Self {
        Self::new(&format!("Player Model Error:\n{value}"))
    }
}
impl From<sqlx::Error> for TournamentManagerError {
    fn from(value: sqlx::Error) -> Self {
        Self::new(&format!("Sqlx Error:\n{:?}", value))
    }
}
impl From<uuid::Error> for TournamentManagerError {
    fn from(value: uuid::Error) -> Self {
        Self::new(&format!("Uuid Error:\n{:?}", value))
    }
}
