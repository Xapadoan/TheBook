use axum::http::StatusCode;
use sqlx::{MySql, Transaction};

use crate::http::app::AppState;

pub async fn begin_transaction<'a>(handler_name: &str, state: &AppState) -> Result<Transaction<'a, MySql>, StatusCode> {
    state.db_pool().begin().await.map_err(|err| {
        eprintln!("[ERROR][{handler_name}] Failed to begin transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

pub async fn commit_transaction<'a>(handler_name: &str, trx: Transaction<'a, MySql>) -> Result<(), StatusCode> {
    trx.commit().await.map_err(|err| {
        eprintln!("[ERROR][{handler_name}] Failed to commit transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}