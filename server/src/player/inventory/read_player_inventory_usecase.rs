use std::fmt::Display;

use shared::inventory::Inventory;
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::repository::{RepositoryError, sql_repository::{RepositoryReadTrx, RepositorySearchTrx, players_inventories::{PlayerInventoriesSearchParams, PlayerInventoryFinalModel, PlayerInventoryModelError}}};

pub struct ReadPlayerInventoryUsecase<'a, 't, R>
where 
	R: RepositorySearchTrx<PlayerInventoriesSearchParams>
		+ RepositoryReadTrx<PlayerInventoryFinalModel> {
	repo: &'a R,
	trx: &'a mut Transaction<'t, MySql>,
}
impl<'a, 't, R> ReadPlayerInventoryUsecase<'a, 't, R>
where
	R: RepositorySearchTrx<PlayerInventoriesSearchParams>
		+ RepositoryReadTrx<PlayerInventoryFinalModel> {
	pub fn new(repo: &'a R, trx: &'a mut Transaction<'t, MySql>) -> Self {
		Self { repo, trx }
	}

	pub async fn exec(self, player_uuid: &Uuid) -> Result<Inventory, ReadPlayerInventoryError> {
		let inventories = self.repo.search_trx(
			&PlayerInventoriesSearchParams { player_uuids: vec![player_uuid.clone()] },
			self.trx,
		).await.map_err(|err| { ReadPlayerInventoryError::FailedToSearchInventory(err) })?;

		if inventories.len() < 1 {
			return Err(ReadPlayerInventoryError::NotFound);
		}

		let inventory = self.repo.read_trx(&inventories[0], self.trx).await.map_err(|err| {
			ReadPlayerInventoryError::FailedToReadInventory(err)
		})?;

		let inventory = Inventory::try_from(inventory).map_err(|err| {
			ReadPlayerInventoryError::InvalidModel(err)
		})?;

		return Ok(inventory);
	}
}

#[derive(Debug)]
pub enum ReadPlayerInventoryError {
	FailedToSearchInventory(RepositoryError),
	NotFound,
	FailedToReadInventory(RepositoryError),
	InvalidModel(PlayerInventoryModelError),
}

impl Display for ReadPlayerInventoryError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::FailedToSearchInventory(e) => writeln!(f, "Failed to search inventory:\n{e}"),
			Self::FailedToReadInventory(e) => writeln!(f, "Failed to read inventory:\n{e}"),
			Self::InvalidModel(e) => writeln!(f, "Invalid model:\n{e}"),
			Self::NotFound => writeln!(f, "Not found"),
		}
	}
}

impl std::error::Error for ReadPlayerInventoryError {}