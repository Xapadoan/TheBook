use shared::equipment::weapon::Weapon;
use sqlx::{
    MySql, Pool, Transaction,
};
use uuid::Uuid;

use crate::repository::{RepositoryCreate, RepositoryError, RepositoryRead, main::{RepositoryDelete, RepositoryUpdate}, sql_repository::{RepositoryCreateTrx, RepositoryDeleteTrx, RepositoryReadTrx, RepositoryUpdateTrx, query_builder::QueryBuilder}};

use super::{weapon_model::WeaponModel, weapon_schemas::{CreateWeaponSchema, UpdateWeaponSchema}};

pub struct WeaponsRepository<'a> {
    pool: &'a Pool<MySql>,
}

impl<'a> WeaponsRepository<'a> {
    pub fn new(pool: &'a Pool<MySql>) -> Self {
        Self { pool }
    }
}

impl<'a> RepositoryCreate<
    Weapon,
    CreateWeaponSchema
> for WeaponsRepository<'a> {
    async fn create(
        &self,
        item: &CreateWeaponSchema,
    ) -> Result<Weapon, RepositoryError> {
        let mut trx = self.pool.begin().await?;

        self.create_trx(item, &mut trx).await?;

        trx.commit().await?;

        let res = self.read(&item.uuid).await?;
        Ok(res)
    }
}
impl<'a> RepositoryCreateTrx<WeaponModel, CreateWeaponSchema> for WeaponsRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreateWeaponSchema, trx: &mut Transaction<'b, MySql>) -> Result<WeaponModel, RepositoryError> {
        sqlx::query!(
            "INSERT INTO weapons (\
                uuid,\
                name,\
                kind,\
                is_sharp,\
                is_two_handed,\
                rupture,\
                additional_damages,\
                attack_stat_modifier,\
                parry_stat_modifier,\
                courage_stat_modifier\
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            item.uuid.to_string(),
            item.name,
            item.kind.as_str(),
            item.is_sharp,
            item.is_two_handed,
            item.rupture,
            item.additional_damages,
            item.attack_stat_modifier,
            item.parry_stat_modifier,
            item.courage_stat_modifier,
        ).execute(&mut **trx).await?;

        self.read_trx(&item.uuid, trx).await
    }
}
impl<'a> RepositoryRead<Weapon> for WeaponsRepository<'a> {
    async fn read(&self, uuid: &uuid::Uuid) -> Result<Weapon, RepositoryError> {
        let mut trx = self.pool.begin().await?;
        let res = self.read_trx(uuid, &mut trx).await?;

        trx.commit().await?;
        Ok(Weapon::try_from(res)?)
    }
}
impl<'a> RepositoryReadTrx<WeaponModel> for WeaponsRepository<'a> {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<WeaponModel, RepositoryError> {
        let model = sqlx::query_as!(
            WeaponModel,
            "SELECT * FROM weapons WHERE uuid=?",
            uuid.to_string(),
        ).fetch_one(&mut **trx).await?;

        Ok(model)
    }
}

impl<'a> RepositoryUpdate<
    Weapon,
    UpdateWeaponSchema
> for WeaponsRepository<'a> {
    async fn update(
        &self,
        uuid: &Uuid,
        item: &UpdateWeaponSchema,
    ) -> Result<Weapon, RepositoryError> {
        let mut trx = self.pool.begin().await?;

        let model = self.update_trx(uuid, item, &mut trx).await?;

        let res = Weapon::try_from(model)?;

        trx.commit().await?;
        Ok(res)
    }
}
impl<'a>RepositoryUpdateTrx<WeaponModel, UpdateWeaponSchema> for WeaponsRepository<'a> {
    async fn update_trx<'b>(&self, uuid: &Uuid, item: &UpdateWeaponSchema, trx: &mut Transaction<'b, MySql>) -> Result<WeaponModel, RepositoryError> {
        sqlx::query!(
            "UPDATE weapons SET rupture=? WHERE uuid=?",
            item.rupture,
            uuid.to_string(),
        ).execute(&mut **trx).await?;

        self.read_trx(uuid, trx).await
    }
}
impl<'a> RepositoryDelete for WeaponsRepository<'a> {
    async fn delete(&self, uuid: &Uuid) -> Result<(), RepositoryError> {
        let mut trx = self.pool.begin().await?;
        self.delete_trx(uuid, &mut trx).await?;

        trx.commit().await?;
        Ok(())
    }
}
impl<'a> RepositoryDeleteTrx for WeaponsRepository<'a> {
    async fn delete_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<(), RepositoryError> {
        sqlx::query!(
            "DELETE FROM weapons WHERE uuid=?",
            uuid.to_string(),
        ).execute(&mut **trx).await?;

        Ok(())
    }
}
