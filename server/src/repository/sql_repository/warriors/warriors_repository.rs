use shared::{equipment::weapon::Weapon, random::Random, warrior::Warrior};
use sqlx::{MySql, Pool, QueryBuilder, Row, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryCreate, RepositoryError, RepositoryRead, sql_repository::{
        RepositoryDeleteTrx, RepositorySearchTrx, RepositoryUpdateTrx, bodies::{BodiesRepository, CreateBodySchema}, trx_repository::{RepositoryCreateTrx, RepositoryReadTrx}, warriors::WarriorsSearchParams, weapons::{CreateWeaponSchema, WeaponsRepository}
    },
};

use super::{CreateWarriorSchema, UpdateWarriorSchema, WarriorFinalModel, WarriorModel};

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
        let weapons_repo = WeaponsRepository::new(self.db_pool);
        let weapon_model = weapons_repo.create_trx(&weapon_schema, trx).await?;

        let warrior_schema = CreateWarriorSchema::new(
            Warrior::random(),
            player_uuid,
            &weapon_schema.uuid,
        );
        let tmp_model = self.create_trx(&warrior_schema, trx).await?;

        let bodies_repo = BodiesRepository::new();
        let body_schema = CreateBodySchema::new(&warrior_schema.uuid);
        let body_parts_model = bodies_repo.create_trx(&body_schema, trx).await?;

        let model = WarriorFinalModel::new(
            tmp_model.warrior_model,
            Some(weapon_model),
            body_parts_model,
        );
        
        Ok(model)
    }
}

impl<'a> RepositoryCreate<Warrior, CreateWarriorSchema> for WarriorsRepository<'a> {
    async fn create(&self, item: &CreateWarriorSchema) -> Result<Warrior, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;
        self.create_trx(item, &mut trx).await?;
        let bodies_repo = BodiesRepository::new();
        let body_schema = CreateBodySchema::new(&item.uuid);
        bodies_repo.create_trx(&body_schema, &mut trx).await?;
        trx.commit().await?;
        
        self.read(&item.uuid).await
    }
}
impl<'a> RepositoryCreateTrx<WarriorFinalModel, CreateWarriorSchema> for WarriorsRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreateWarriorSchema, trx: &mut Transaction<'b, MySql>) -> Result<WarriorFinalModel, RepositoryError> {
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
            .execute(&mut **trx)
            .await?;
        let bodies_repo = BodiesRepository::new();
        let body_schema = CreateBodySchema::new(&item.uuid);
        bodies_repo.create_trx(&body_schema, trx).await?;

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
        let warrior = sqlx::query_as!(
            WarriorModel,
            "SELECT * FROM warriors WHERE uuid = ?",
            uuid.to_string(),
        )
            .fetch_one(&mut **trx)
            .await?;
        let bodies_repo = BodiesRepository::new();
        let body_parts = bodies_repo.read_trx(uuid, trx).await?;
        let weapon = match &warrior.weapon_uuid {
            None => None,
            Some(weapon_uuid) => {
                let weapon_uuid = Uuid::parse_str(&weapon_uuid)?;
                let weapons_repo = WeaponsRepository::new(self.db_pool);
                let weapon = weapons_repo.read_trx(&weapon_uuid, trx).await?;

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
impl<'a> RepositoryDeleteTrx for WarriorsRepository<'a> {
    async fn delete_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<(), RepositoryError> {
        sqlx::query!(
            "DELETE FROM warriors WHERE uuid = ?",
            uuid.to_string()
        ).execute(&mut **trx).await?;

        Ok(())
    }
}
impl<'a> RepositorySearchTrx<WarriorsSearchParams> for WarriorsRepository<'a> {
    async fn search_trx<'b>(&self, search_params: &WarriorsSearchParams, trx: &mut Transaction<'b, MySql>) -> Result<Vec<Uuid>, RepositoryError> {
        if !search_params.has_filters() {
            eprintln!("[WARN][WarriorsRepository.search_trx] Called with no filters");
            return Ok(vec![])
        }

        let mut query: QueryBuilder<MySql> = QueryBuilder::new("SELECT (uuid) FROM warriors");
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
