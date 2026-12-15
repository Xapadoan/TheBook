use sqlx::{
    MySql, Transaction,
};
use uuid::Uuid;

use crate::repository::{
    RepositoryError, sql_repository::{
        RepositoryCreateTrx, trx_repository::RepositoryReadTrx
    }
};

use super::{CreateProtectionSchema, ProtectionModel};

pub struct ProtectionsRepository;
impl ProtectionsRepository {
    pub fn new() -> Self {
        Self {}
    }
}

impl RepositoryReadTrx<ProtectionModel> for ProtectionsRepository {
    async fn read_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> Result<ProtectionModel, RepositoryError> {
        let protection = sqlx::query_as!(
			ProtectionModel,
			"SELECT * FROM protections WHERE uuid = ? LIMIT 1",
			uuid.to_string()
		).fetch_one(&mut **trx).await?;

		Ok(protection)
    }
}
impl RepositoryCreateTrx<ProtectionModel, CreateProtectionSchema> for ProtectionsRepository {
    async fn create_trx<'a>(&self, item: &CreateProtectionSchema, trx: &mut Transaction<'a, MySql>) -> Result<ProtectionModel, RepositoryError> {
        sqlx::query!(
            "INSERT INTO protections (\
                uuid,\
                name,\
                kind,\
                rupture,\
                damage_reduction,\
                dexterity_stat_modifier,\
                courage_stat_modifier\
            ) VALUES (?, ?, ?, ?, ?, ?, ?)",
            item.uuid.to_string(),
            item.name,
            item.kind.as_str(),
            item.rupture,
            item.damage_reduction,
            item.dexterity_stat_modifier,
            item.courage_stat_modifier,
        ).execute(&mut **trx).await?;

        self.read_trx(&item.uuid, trx).await
    }
}
