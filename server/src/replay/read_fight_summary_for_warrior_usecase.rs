use std::{fmt::Display, fs, io, path::PathBuf};

use shared::replay::FightReplaySummary;
use uuid::Uuid;

use super::Replay;

pub struct ReadFightSummaryForWarriorUsecase;

impl ReadFightSummaryForWarriorUsecase {
    pub fn new() -> Self {
        Self {}
    }

    fn round_summary(replay_uuid: &Uuid, round_index: u8) -> Result<Vec<FightReplaySummary>, ReadFightSummaryForWarriorUsecaseError> {
        let mut path = PathBuf::from(Replay::root_dir());
        path.push(replay_uuid.to_string());
        path.push(&format!("round_{round_index}"));
        path.push("summary.replay");
        let serialized_summaries = fs::read_to_string(path).map_err(|err| {
            ReadFightSummaryForWarriorUsecaseError::FailedToReadRoundSummary(err)
        })?;
        let summaries: Vec<FightReplaySummary> = serde_json::from_str(&serialized_summaries).map_err(|err| {
            ReadFightSummaryForWarriorUsecaseError::InvalidData(err)
        })?;
        Ok(summaries)
    }

    pub fn exec(&self, replay_uuid: &Uuid, warrior_uuid: &Uuid, round_index: u8) -> Result<FightReplaySummary, ReadFightSummaryForWarriorUsecaseError> {
        let round_summary = Self::round_summary(replay_uuid, round_index)?;
        for fight in round_summary {
            if fight.blue_corner_uuid() == warrior_uuid || fight.red_corner_uuid() == warrior_uuid {
                return Ok(fight);
            }
        }
        return Err(ReadFightSummaryForWarriorUsecaseError::NotFound);
    }
}

pub enum ReadFightSummaryForWarriorUsecaseError {
    FailedToReadRoundSummary(io::Error),
    NotFound,
    InvalidData(serde_json::Error)
}

impl Display for ReadFightSummaryForWarriorUsecaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            &Self::FailedToReadRoundSummary(e) => writeln!(f, "Failed to read round summary:\n{e}"),
            &Self::InvalidData(e) => writeln!(f, "Invalid data:\n{e}"),
            &Self::NotFound => writeln!(f, "Not found"),
        }
    }
}
