use shared::warrior::body::body_part::ALL_BODY_PARTS;
use sqlx::{MySql, QueryBuilder, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryError, sql_repository::{
        RepositoryCreateTrx,
        bodies::{
            body_model::BodyModel,
            body_schemas::{CreateBodySchema, UpdateBodySchema}
        },
        body_parts::{BodyPartFinalModel, BodyPartModel, BodyPartsRepository},
        protections::ProtectionsRepository,
        trx_repository::{RepositoryDeleteTrx, RepositoryReadTrx, RepositoryUpdateTrx}
    }
};

pub struct BodiesRepository;

impl BodiesRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl RepositoryCreateTrx<BodyModel, CreateBodySchema> for BodiesRepository {
    async fn create_trx<'a>(&self, schema: &CreateBodySchema, trx: &mut Transaction<'a, MySql>) -> Result<BodyModel, RepositoryError> {
        if schema.0.len() == 0 {
            return Ok(vec![])
        }
        if schema.0.len() > ALL_BODY_PARTS.len() {
            return Err(RepositoryError::new(format!("Too much body parts for a single body ({})", schema.0.len())));
        }
		let warrior_uuid = schema.0[0].warrior_uuid.clone();

        let mut query: QueryBuilder<MySql> = QueryBuilder::new("INSERT INTO body_parts (uuid, warrior_uuid, kind)");
        query.push_values(&schema.0, |mut q, part_schema| {
            q.push_bind(part_schema.uuid.to_string());
            q.push_bind(part_schema.warrior_uuid.to_string());
            q.push_bind(part_schema.kind.to_string());
        });

        query.build().execute(&mut **trx).await?;

		self.read_trx(&warrior_uuid, trx).await
    }
}

impl RepositoryReadTrx<BodyModel> for BodiesRepository {
	async fn read_trx<'a>(&self, warrior_uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<BodyModel, RepositoryError> {
		let tmp_model = sqlx::query_as!(
			BodyPartModel,
			"SELECT * FROM body_parts WHERE warrior_uuid = ?",
			warrior_uuid.to_string(),
		).fetch_all(&mut **trx).await?;

        let protections_repo = ProtectionsRepository::new();
        let mut body = vec![];
        for part in tmp_model {
            let mut protection_model = None;
            if let Some(uuid_str) = part.protection_uuid.as_ref() {
                let p_uuid = Uuid::parse_str(uuid_str)?;
                let model = protections_repo.read_trx(&p_uuid, trx).await?;
                protection_model = Some(model)
            }

            body.push(BodyPartFinalModel::new(part, protection_model));
        }

		Ok(body)
	}
}

impl RepositoryUpdateTrx<BodyModel, UpdateBodySchema> for BodiesRepository {
    async fn update_trx<'a>(&self, warrior_uuid: &Uuid, item: &UpdateBodySchema, trx: &mut Transaction<'a, MySql>) -> Result<BodyModel, RepositoryError> {
		let old_body = self.read_trx(warrior_uuid, trx).await?;

        // Should use DI here, will think about it once got rid of ugly query builders
        let body_part_repo = BodyPartsRepository::new();

        let mut new_body: BodyModel = vec![];
		for old_body_part in old_body {
			let part_uuid = Uuid::parse_str(&old_body_part.body_part_model.uuid)?;
			if let Some(body_part_schema) = item.0.get(&old_body_part.body_part_model.uuid) {
				let new_body_part = body_part_repo.update_trx(&part_uuid, body_part_schema, trx).await?;
                new_body.push(new_body_part);
			} else {
                body_part_repo.delete_trx(&part_uuid, trx).await?;
			}
		}

		Ok(new_body)
    }
}