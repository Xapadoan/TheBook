use std::{error::Error, fmt::Display};
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use shared::health::MutablePassiveHealing;
use shared::warrior::Warrior;

use crate::repository::{
	RepositoryError,
	sql_repository::{
		RepositoryReadTrx,
		RepositoryUpdateTrx,
		warriors::{UpdateWarriorSchema, WarriorFinalModel}
	}
};

pub struct ApplyPassiveHealingUsecase<'a, 't, T>
where T: RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>
{
	repo: &'a T,
	trx: &'a mut Transaction<'t, MySql>,
}

impl<'a, 't, T> ApplyPassiveHealingUsecase<'a, 't, T>
where T:
	RepositoryReadTrx<WarriorFinalModel> +
	RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>
{
	pub fn new(repo: &'a T, trx: &'a mut Transaction<'t, MySql>) -> Self {
		Self { repo, trx }
	}

	pub async fn exec(self, warrior_uuids: &[Uuid]) -> Result<(), ApplyPassiveHealingUsecaseError> {
		for uuid in warrior_uuids {
			let warrior_model = self.repo.read_trx(uuid, self.trx).await
				.map_err(|err| ApplyPassiveHealingUsecaseError::FailedToReadWarrior(err))?;
			let mut warrior = Warrior::try_from(warrior_model)
				.map_err(|err| ApplyPassiveHealingUsecaseError::InvalidModel(err))?;
			warrior.passive_heal();
			self.repo.update_trx(uuid, &UpdateWarriorSchema::from(&warrior), self.trx).await
				.map_err(|err| { ApplyPassiveHealingUsecaseError::FailedToUpdateWarrior(err) })?;
		}

		Ok(())
	}
}

#[derive(Debug)]
pub enum ApplyPassiveHealingUsecaseError {
	InvalidModel(uuid::Error),
	FailedToReadWarrior(RepositoryError),
	FailedToUpdateWarrior(RepositoryError),
}

impl Display for ApplyPassiveHealingUsecaseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match &self {
			&Self::InvalidModel(e) => writeln!(f, "Invalid model:\n{e}"),
			&Self::FailedToReadWarrior(e) => writeln!(f, "Failed to read warrior:\n{e}"),
			&Self::FailedToUpdateWarrior(e) => writeln!(f, "Failed to update warrior:\n{e}"),
		}
	}
}

impl Error for ApplyPassiveHealingUsecaseError {}
