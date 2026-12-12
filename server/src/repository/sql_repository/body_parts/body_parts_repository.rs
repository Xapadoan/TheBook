use shared::warrior::body::body_part::ALL_BODY_PARTS;
use sqlx::{
	MySql,
	Transaction,
	mysql::{MySqlArguments, MySqlRow},
	query::{Map, Query}
};
use uuid::Uuid;

use crate::repository::{
	RepositoryError, sql_repository::{
		body_parts::BodyPartFinalModel,
		protections::{ProtectionModel, ProtectionsRepository},
		query_builder::QueryBuilder,
		trx_repository::{RepositoryDeleteTrx, RepositoryReadTrx, RepositoryUpdateTrx}
	}
};

use super::{BodyPartModel, CreateBodyPartSchema, UpdateBodyPartSchema};

pub struct BodyPartsQueryBuilder {}
impl BodyPartsQueryBuilder {
		pub fn new() -> Self {
				Self {}
		}
		pub fn create_entire_body_query(warrior_uuid: &Uuid) -> Query<'_, MySql, MySqlArguments> {
				let schemas = ALL_BODY_PARTS.map(
						|kind| {
								CreateBodyPartSchema::new(&kind, warrior_uuid)
						}
				);
				sqlx::query!(
						"INSERT INTO body_parts \
								(uuid, warrior_uuid, kind) \
						VALUES \
						(?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?),\
						(?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?),\
						(?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?),\
						(?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?),\
						(?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?), (?, ?, ?)",
						schemas[0].uuid.to_string(), schemas[0].warrior_uuid.to_string(), schemas[0].kind.to_string(),
						schemas[1].uuid.to_string(), schemas[1].warrior_uuid.to_string(), schemas[1].kind.to_string(),
						schemas[2].uuid.to_string(), schemas[2].warrior_uuid.to_string(), schemas[2].kind.to_string(),
						schemas[3].uuid.to_string(), schemas[3].warrior_uuid.to_string(), schemas[3].kind.to_string(),
						schemas[4].uuid.to_string(), schemas[4].warrior_uuid.to_string(), schemas[4].kind.to_string(),
						schemas[5].uuid.to_string(), schemas[5].warrior_uuid.to_string(), schemas[5].kind.to_string(),
						schemas[6].uuid.to_string(), schemas[6].warrior_uuid.to_string(), schemas[6].kind.to_string(),
						schemas[7].uuid.to_string(), schemas[7].warrior_uuid.to_string(), schemas[7].kind.to_string(),
						schemas[8].uuid.to_string(), schemas[8].warrior_uuid.to_string(), schemas[8].kind.to_string(),
						schemas[9].uuid.to_string(), schemas[9].warrior_uuid.to_string(), schemas[9].kind.to_string(),

						schemas[10].uuid.to_string(), schemas[10].warrior_uuid.to_string(), schemas[10].kind.to_string(),
						schemas[11].uuid.to_string(), schemas[11].warrior_uuid.to_string(), schemas[11].kind.to_string(),
						schemas[12].uuid.to_string(), schemas[12].warrior_uuid.to_string(), schemas[12].kind.to_string(),
						schemas[13].uuid.to_string(), schemas[13].warrior_uuid.to_string(), schemas[13].kind.to_string(),
						schemas[14].uuid.to_string(), schemas[14].warrior_uuid.to_string(), schemas[14].kind.to_string(),
						schemas[15].uuid.to_string(), schemas[15].warrior_uuid.to_string(), schemas[15].kind.to_string(),
						schemas[16].uuid.to_string(), schemas[16].warrior_uuid.to_string(), schemas[16].kind.to_string(),
						schemas[17].uuid.to_string(), schemas[17].warrior_uuid.to_string(), schemas[17].kind.to_string(),
						schemas[18].uuid.to_string(), schemas[18].warrior_uuid.to_string(), schemas[18].kind.to_string(),
						schemas[19].uuid.to_string(), schemas[19].warrior_uuid.to_string(), schemas[19].kind.to_string(),

						schemas[20].uuid.to_string(), schemas[20].warrior_uuid.to_string(), schemas[20].kind.to_string(),
						schemas[21].uuid.to_string(), schemas[21].warrior_uuid.to_string(), schemas[21].kind.to_string(),
						schemas[22].uuid.to_string(), schemas[22].warrior_uuid.to_string(), schemas[22].kind.to_string(),
						schemas[23].uuid.to_string(), schemas[23].warrior_uuid.to_string(), schemas[23].kind.to_string(),
						schemas[24].uuid.to_string(), schemas[24].warrior_uuid.to_string(), schemas[24].kind.to_string(),
				)
		}

		pub fn read_entire_body_query(warrior_uuid: &Uuid) -> Map<
						'static,
						MySql,
						impl FnMut(MySqlRow) -> Result<BodyPartModel, sqlx::Error>,
						MySqlArguments
				> {
				sqlx::query_as!(
						BodyPartModel,
						"SELECT * FROM body_parts WHERE warrior_uuid = ?",
						warrior_uuid.to_string(),
				)
		}
}
impl QueryBuilder for BodyPartsQueryBuilder {
		type Model = BodyPartModel;
		type CreateSchema = CreateBodyPartSchema;
		type UpdateSchema = UpdateBodyPartSchema;

		fn create_query(item: &Self::CreateSchema) -> Query<'static, MySql, MySqlArguments> {
				sqlx::query!(
						"INSERT INTO body_parts (\
								uuid,\
								warrior_uuid,\
								kind\
						) VALUES (?, ?, ?)",
						item.uuid.to_string(),
						item.warrior_uuid.to_string(),
						item.kind.to_string(),
				)
		}

		fn read_query(uuid: &Uuid) -> Map<
						'static,
						MySql,
						impl FnMut(MySqlRow) -> Result<Self::Model, sqlx::Error>,
						MySqlArguments
				> {
				sqlx::query_as!(
						Self::Model,
						"SELECT * FROM body_parts WHERE uuid=?",
						uuid.to_string(),
				)
		}

		fn list_query() -> Map<
						'static,
						MySql,
						impl FnMut(MySqlRow) -> Result<Self::Model, sqlx::Error>,
						MySqlArguments
				> {
				sqlx::query_as!(
						Self::Model,
						"SELECT * FROM body_parts",
				)
		}

		fn update_query(uuid: &Uuid, item: &Self::UpdateSchema) -> Query<'static, MySql, MySqlArguments> {
				sqlx::query!(
						"UPDATE body_parts SET is_broken = ?, protection_uuid = ? WHERE uuid = ?",
						item.is_broken,
						item.protection_uuid,
						uuid.to_string()
				)
		}

		fn delete_query(uuid: &Uuid) -> Query<'static, MySql, MySqlArguments> {
				sqlx::query!(
						"DELETE FROM body_parts WHERE uuid = ?",
						uuid.to_string(),
				)
		}
}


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
