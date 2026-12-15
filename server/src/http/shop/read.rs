use std::sync::Arc;

use axum::{extract::State, http::StatusCode, Json};
use serde_json::{json, Value};

use crate::{http::app::AppState, shop::ShopManager};

pub async fn read_shop(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Value>, StatusCode> {
    let mut trx = state.db_pool().begin().await.map_err(|err| {
        eprintln!("Failed to begin transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let manager = ShopManager::new();

    let shop = manager.read_shop(&mut trx).await;
    if let Err(err) = shop {
        eprintln!("[ERROR][read_shop] Failed to read shop:\n{err:?}");
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let shop = shop.unwrap();

    trx.commit().await.map_err(|err| {
        eprintln!("[ERROR][read_shop] Failed to commit transaction:\n{err:?}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok(Json(json!(shop)))
}