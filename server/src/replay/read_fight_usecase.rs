use std::{error::Error, fmt::Display, fs, io, path::PathBuf};

use shared::replay::{FightReplay, FightReplaySummary, turn_summary::TurnSummary};
use uuid::Uuid;

use super::Replay;

pub struct ReadFightUsecase;

impl ReadFightUsecase {
    pub fn exec(replay_uuid: &Uuid, fight_summary: &FightReplaySummary) -> Result<FightReplay, ReadFightUsecaseError> {
        let mut path = PathBuf::from(Replay::root_dir());
        path.push(replay_uuid.to_string());
        path.push(fight_summary.replay_uuid().to_string());
        path.push("turns.replay");
        let serialized_turns = fs::read_to_string(path)
            .map_err(|err| ReadFightUsecaseError::FailedToReadTurns(err))?;
        let turns: Vec<TurnSummary> = serde_json::from_str(&serialized_turns)
            .map_err(|err| ReadFightUsecaseError::InvalidData(err))?;
        Ok(FightReplay::new(
            fight_summary.replay_uuid().clone(),
            fight_summary.blue_corner_uuid().clone(),
            fight_summary.red_corner_uuid().clone(),
            turns
        ))
    }
}

#[derive(Debug)]
pub enum ReadFightUsecaseError {
    FailedToReadTurns(io::Error),
    InvalidData(serde_json::Error),
}

impl Display for ReadFightUsecaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            &Self::FailedToReadTurns(e) => writeln!(f, "Failed to read fight:\n{e}"),
            &Self::InvalidData(e) => writeln!(f, "Invalid data:\n{e}"),
        }
    }
}

impl Error for ReadFightUsecaseError {}
