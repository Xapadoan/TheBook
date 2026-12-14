use sqlx::{
	MySql,
	Transaction,
};
use uuid::Uuid;

use crate::repository::{
	RepositoryError, sql_repository::{
		body_parts::BodyPartFinalModel,
		protections::{ProtectionModel, ProtectionsRepository},
		trx_repository::{RepositoryDeleteTrx, RepositoryReadTrx, RepositoryUpdateTrx}
	}
};

use super::{BodyPartModel, UpdateBodyPartSchema};

pub struct BodyPartsRepository;
impl BodyPartsRepository {
	pub fn new() -> Self {
		Self {}
	}
}

impl RepositoryUpdateTrx<BodyPartFinalModel, UpdateBodyPartSchema> for BodyPartsRepository {
	async fn update_trx<'a>(&self, uuid: &Uuid, schema: &UpdateBodyPartSchema, trx: &mut Transaction<'a, MySql>) -> Result<BodyPartFinalModel, RepositoryError> {
		sqlx::query!(
			"UPDATE body_parts SET is_broken = ?, protection_uuid = ? WHERE uuid = ?",
			schema.is_broken,
			schema.protection_uuid,
			uuid.to_string()
		).execute(&mut **trx).await?;

		self.read_trx(uuid, trx).await
	}
}

impl RepositoryReadTrx<BodyPartFinalModel> for BodyPartsRepository {
	async fn read_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<BodyPartFinalModel, RepositoryError> {
		let body_part_model: BodyPartModel = sqlx::query_as!(
			BodyPartModel,
			"SELECT * FROM body_parts WHERE uuid = ? LIMIT 1",
			uuid.to_string()
		).fetch_one(&mut **trx).await?;

		if body_part_model.protection_uuid.is_none() {
			return Ok(BodyPartFinalModel { body_part_model, protection_model: None });
		}
		let protection_uuid = Uuid::parse_str(body_part_model.protection_uuid.as_ref().unwrap())?;
		let protection_repo = ProtectionsRepository::new();
		let protection_model: ProtectionModel = protection_repo.read_trx(&protection_uuid, trx).await?;

		Ok(BodyPartFinalModel { body_part_model, protection_model: Some(protection_model) })
	}
}

impl RepositoryDeleteTrx for BodyPartsRepository {
	async fn delete_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<(), RepositoryError> {
		sqlx::query!("DELETE FROM body_parts WHERE uuid = ?", uuid.to_string()).execute(&mut **trx).await?;
		Ok(())
	}
}
