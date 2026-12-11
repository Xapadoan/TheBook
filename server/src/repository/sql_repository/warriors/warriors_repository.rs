use shared::{equipment::weapon::Weapon, random::Random, warrior::Warrior};
use sqlx::{MySql, Pool, QueryBuilder as SQLXQueryBuilder, Row, Transaction, mysql::MySqlArguments, query::{Map, Query}};
use uuid::Uuid;

use crate::repository::{
    RepositoryCreate, RepositoryDelete, RepositoryError, RepositoryRead, RepositoryUpdate, sql_repository::{
        RepositorySearchTrx, RepositoryUpdateTrx, body_parts::{BodyPartFinalModel, BodyPartsQueryBuilder}, query_builder::QueryBuilder, trx_repository::{RepositoryCreateTrx, RepositoryReadTrx}, warriors::WarriorsSearchParams, weapons::{CreateWeaponSchema, WeaponsQueryBuilder}
    },
};

use super::{CreateWarriorSchema, UpdateWarriorSchema, WarriorFinalModel, WarriorModel};

pub struct WarriorsQueryBuilder;
impl WarriorsQueryBuilder {
    pub fn read_player_warriors(player_uuid: &Uuid) -> Map<
            'static,
            MySql,
            impl FnMut(sqlx::mysql::MySqlRow) -> Result<WarriorModel, sqlx::Error>,
            MySqlArguments
        > {
            sqlx::query_as!(
                WarriorModel,
                "SELECT * FROM warriors WHERE player_uuid = ?",
                player_uuid.to_string(),
            )
        }
}
impl QueryBuilder for WarriorsQueryBuilder {
    type Model = WarriorModel;
    type CreateSchema = CreateWarriorSchema;
    type UpdateSchema = UpdateWarriorSchema;

    fn create_query(item: &Self::CreateSchema) -> Query<'static, MySql, MySqlArguments> {
        sqlx::query!(
            "INSERT INTO warriors (\
                uuid,\
                player_uuid,\
                name,\
                current_health,\
                max_health,\
                nat_attack,\
                nat_parry,\
                nat_courage,\
                nat_dexterity,\
                nat_strength,\
                weapon_uuid\
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            item.uuid.to_string(),
            item.player_uuid.to_string(),
            item.name,
            item.health,
            item.health,
            item.nat_attack,
            item.nat_parry,
            item.nat_courage,
            item.nat_dexterity,
            item.nat_strength,
            item.weapon_uuid,
        )
    }

    fn read_query(uuid: &Uuid) -> Map<
            'static,
            MySql,
            impl FnMut(sqlx::mysql::MySqlRow) -> Result<Self::Model, sqlx::Error>,
            MySqlArguments
        > {
        sqlx::query_as!(
            Self::Model,
            "SELECT * FROM warriors WHERE uuid = ?",
            uuid.to_string(),
        )
    }

    fn list_query() -> sqlx::query::Map<
            'static,
            MySql,
            impl FnMut(sqlx::mysql::MySqlRow) -> Result<Self::Model, sqlx::Error>,
            MySqlArguments
        > {
        sqlx::query_as!(
            Self::Model,
            "SELECT * FROM warriors",
        )
    }

    fn update_query(_: &Uuid, _: &Self::UpdateSchema) -> Query<'static, MySql, MySqlArguments> {
        panic!("DEPRECATED")
    }

    fn delete_query(uuid: &Uuid) -> Query<'static, MySql, MySqlArguments> {
        sqlx::query!(
            "DELETE FROM warriors WHERE uuid = ?",
            uuid.to_string()
        )
    }
}

pub struct WarriorsRepository<'a> {
    db_pool: &'a Pool<MySql>,
}
impl<'a> WarriorsRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }
    // Should this be here ?
    // Or on a higher level of abstraction ?
    pub async fn create_random(&self, player_uuid: &Uuid) -> Result<Warrior, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        let warrior = self.create_random_trx(player_uuid, &mut trx).await?;
        trx.commit().await?;

        let warrior = Warrior::try_from(warrior)?;
        Ok(warrior)
    }

    pub async fn create_random_trx<'b>(&self, player_uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<WarriorFinalModel, RepositoryError> {
        let weapon_schema = CreateWeaponSchema::from(&Weapon::random());
        WeaponsQueryBuilder::create_query(&weapon_schema)
            .execute(&mut **trx)
            .await?;

        let warrior_schema = CreateWarriorSchema::new(
            Warrior::random(),
            player_uuid,
            &weapon_schema.uuid,
        );
        WarriorsQueryBuilder::create_query(&warrior_schema)
            .execute(&mut **trx)
            .await?;
        BodyPartsQueryBuilder::create_entire_body_query(&warrior_schema.uuid)
                .execute(&mut **trx)
                .await?;
        
        self.read_trx(&warrior_schema.uuid, trx).await
    }
}

impl<'a> RepositoryCreate<Warrior, CreateWarriorSchema> for WarriorsRepository<'a> {
    async fn create(&self, item: &CreateWarriorSchema) -> Result<Warrior, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;
        WarriorsQueryBuilder::create_query(item)
            .execute(&mut *trx)
            .await?;
        BodyPartsQueryBuilder::create_entire_body_query(&item.uuid)
            .execute(&mut *trx)
            .await?;
        trx.commit().await?;
        
        self.read(&item.uuid).await
    }
}
impl<'a> RepositoryCreateTrx<WarriorFinalModel, CreateWarriorSchema> for WarriorsRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreateWarriorSchema, trx: &mut Transaction<'b, MySql>) -> Result<WarriorFinalModel, RepositoryError> {
        WarriorsQueryBuilder::create_query(item)
            .execute(&mut **trx)
            .await?;
        BodyPartsQueryBuilder::create_entire_body_query(&item.uuid)
            .execute(&mut **trx)
            .await?;

        self.read_trx(&item.uuid, trx).await
    }
}
impl<'a> RepositoryRead<Warrior> for WarriorsRepository<'a> {
    async fn read(&self, uuid: &Uuid) -> Result<Warrior, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        let warrior = self.read_trx(uuid, &mut trx).await?;
        trx.commit().await?;
        let warrior = Warrior::try_from(warrior)?;

        Ok(warrior)
    }
}
impl<'a> RepositoryReadTrx<WarriorFinalModel> for WarriorsRepository<'a> {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<WarriorFinalModel, RepositoryError> {
        let warrior = WarriorsQueryBuilder::read_query(uuid)
            .fetch_one(&mut **trx)
            .await?;
        let body_parts = BodyPartsQueryBuilder::read_entire_body_query(&uuid)
            .fetch_all(&mut **trx)
            .await?;
        let body_parts = body_parts
            .into_iter()
            .map(|part| { BodyPartFinalModel::new(part, None) })
            .collect();
        let weapon = match &warrior.weapon_uuid {
            None => None,
            Some(weapon_uuid) => {
                let weapon_uuid = Uuid::parse_str(&weapon_uuid)?;
                let weapon = WeaponsQueryBuilder::read_query(&weapon_uuid)
                    .fetch_one(&mut **trx)
                    .await?;

                Some(weapon)
            }
        };

        Ok(WarriorFinalModel::new(warrior, weapon, body_parts))
    }
}
impl<'a> RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema> for WarriorsRepository<'a> {
    async fn update_trx<'b>(&self, uuid: &Uuid, item: &UpdateWarriorSchema, trx: &mut Transaction<'b, MySql>) -> Result<WarriorFinalModel, RepositoryError> {
        sqlx::query!(
            "UPDATE warriors SET \
                current_health = ?,\
                max_health = ?,\
                tournament_uuid = ?,\
                nat_attack = ?,\
                nat_parry = ?,\
                nat_courage = ?,\
                nat_dexterity = ?,\
                nat_strength = ?,\
                last_passive_heal = ?,\
                experience = ?,\
                level = ?,\
                weapon_uuid = ? \
            WHERE uuid = ?",
            item.current_health,
            item.max_health,
            item.tournament_uuid,
            item.nat_attack,
            item.nat_parry,
            item.nat_courage,
            item.nat_dexterity,
            item.nat_strength,
            item.last_passive_heal,
            item.experience,
            item.level,
            item.weapon_uuid,
            uuid.to_string(),
        ).execute(&mut **trx).await?;

        self.read_trx(uuid, trx).await
    }
}
impl<'a> RepositoryDelete for WarriorsRepository<'a> {
    async fn delete(&self, uuid: &Uuid) -> Result<(), RepositoryError> {
        WarriorsQueryBuilder::delete_query(uuid).execute(self.db_pool).await?;

        Ok(())
    }
}
impl<'a> RepositorySearchTrx<WarriorsSearchParams> for WarriorsRepository<'a> {
    async fn search_trx<'b>(&self, search_params: &WarriorsSearchParams, trx: &mut Transaction<'b, MySql>) -> Result<Vec<Uuid>, RepositoryError> {
        if !search_params.has_filters() {
            eprintln!("[WARN][WarriorsRepository.search_trx] Called with no filters");
            return Ok(vec![])
        }

        let mut query: SQLXQueryBuilder<MySql> = SQLXQueryBuilder::new("SELECT (uuid) FROM warriors");
        if !search_params.player_uuids.is_empty() {
            query.push(" WHERE player_uuid IN (");
            let mut separated = query.separated(", ");
            for uuid in &search_params.player_uuids {
                separated.push_bind(uuid.to_string());
            }
            separated.push_unseparated(")");
        }

        let uuids: Vec<Uuid> = query.build()
            .try_map(|row| {
                let u: String = row.try_get("uuid")?;
                let uuid = Uuid::parse_str(&u)
                    .map_err(|e| { sqlx::Error::ColumnDecode { index: "uuid".to_string(), source: Box::new(e) } })?;
                return Ok(uuid);
            })
            .fetch_all(&mut **trx)
            .await?;

        Ok(uuids)
    }
}
