use std::path::PathBuf;

use axum::{Extension, Json, extract::Query, http::StatusCode};
use serde::Deserialize;
use serde_json::{json, Value};
use shared::{replay::FightReplaySummary, warrior::Warrior};
use uuid::Uuid;

use crate::{replay::{ReadFightSummaryForWarriorUsecase, ReadFightUsecase, ReadFightWarriorsUsecase, Replay}, repository::FileRepository};

#[axum::debug_handler]
pub async fn read_fight(
    Extension(replay): Extension<Replay>,
    Query(fight_summary): Query<FightReplaySummary>,
) -> Result<Json<Value>, StatusCode> {
    let fight = ReadFightUsecase::exec(replay.uuid(), &fight_summary).map_err(|err| {
        eprintln!("[ERROR][read_fight] Failed to read fight:\n{err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let mut path = PathBuf::from(Replay::root_dir());
        path.push(replay.uuid().to_string());
        path.push(fight_summary.replay_uuid().to_string());
    let warriors_repo: FileRepository<Warrior> = FileRepository::build(path).map_err(|err| {
        eprintln!("[ERROR][read_fight] Failed to build warriors repository:\n{err}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let read_warriors_usecase = ReadFightWarriorsUsecase::new(&warriors_repo);
    let warriors = read_warriors_usecase.exec(&fight_summary).await
        .map_err(|err| {
            eprintln!("[ERROR][read_fight] Failed to read warriors:\n{err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!((fight, warriors))))
}

#[derive(Debug, Deserialize)]
pub struct RoundQuery {
    round_index: u8,
    warrior: Uuid,
}

#[axum::debug_handler]
pub async fn read_fight_summary_for_warrior(
    Extension(replay): Extension<Replay>,
    Query(query): Query<RoundQuery>,
) -> Result<Json<Value>, StatusCode> {
    let usecase = ReadFightSummaryForWarriorUsecase::new();
    let summary = usecase.exec(replay.uuid(), &query.warrior, query.round_index)
        .map_err(|err| {
            eprintln!("[ERROR][read_fight_summary_for_warrior] Failed to read fight summary for warrior:\n{err}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?;
    Ok(Json(json!(summary)))
}