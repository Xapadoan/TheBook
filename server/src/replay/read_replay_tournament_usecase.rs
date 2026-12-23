use std::error::Error;
use std::fmt::Display;
use std::{fs, io};
use std::path::PathBuf;

use shared::tournament::Tournament;
use uuid::Uuid;

use super::Replay;


pub struct ReadReplayTournamentUsecase;

impl ReadReplayTournamentUsecase {
    pub fn new() -> Self {
        Self {}
    }

    pub fn exec(&self, uuid: &Uuid) -> Result<Tournament, ReadReplayTournamentUsecaseError> {
        let mut path = PathBuf::from(Replay::root_dir());
        path.push(uuid.to_string());
        path.push("initial_state.replay");
        let serialized_tournament = fs::read_to_string(path)
            .map_err(|err| ReadReplayTournamentUsecaseError::FailedToReadTournament(err))?;
        let tournament: Tournament = serde_json::from_str(&serialized_tournament)
            .map_err(|err| ReadReplayTournamentUsecaseError::InvalidData(err))?;
        Ok(tournament)
    }
}

#[derive(Debug)]
pub enum ReadReplayTournamentUsecaseError {
    FailedToReadTournament(io::Error),
    InvalidData(serde_json::Error),
}

impl Display for ReadReplayTournamentUsecaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            &Self::FailedToReadTournament(e) => writeln!(f, "Failed to read tournament:\n{e}"),
            &Self::InvalidData(e) => writeln!(f, "Invalid data:\n{e}")
        }
    }
}

impl Error for ReadReplayTournamentUsecaseError {}
