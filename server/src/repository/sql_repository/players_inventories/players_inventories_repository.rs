use sqlx::{
    MySql, Pool, Row, Transaction, mysql::{MySqlArguments, MySqlRow}, query::{self, Map, Query}, query_builder::QueryBuilder as SQLXQueryBuilder
};
use uuid::Uuid;

use crate::repository::{
    RepositoryCreate, RepositoryError, RepositoryRead, sql_repository::{
        QueryBuilder, RepositoryUpdateTrx, players_inventories::PlayerInventoriesSearchParams, protections::ProtectionsQueryBuilder, trx_repository::{RepositoryCreateTrx, RepositoryReadTrx, RepositorySearchTrx}, weapons::WeaponsQueryBuilder
    }
};

use super::{
    player_inventory_model::{
        PlayerInventorySlotFinalModel,
        PlayerInventorySlotModel
    },
    CreatePlayerInventorySchema,
    PlayerInventoryFinalModel,
    PlayerInventoryModel,
    UpdatePlayerInventorySchema
};

pub struct PlayersInventoriesQueryBuilder;
impl PlayersInventoriesQueryBuilder {
    fn update_player_gold_query(player_uuid: &Uuid, gold: u32) -> Query<'static, MySql, MySqlArguments> {
        sqlx::query!(
            "UPDATE players_inventories SET gold = ? WHERE player_uuid = ?",
            gold,
            player_uuid.to_string(),
        )
    }
    fn read_slots_query(inventory_uuid: &Uuid) -> Map<
        'static,
        MySql,
        impl FnMut(MySqlRow) -> Result<PlayerInventorySlotModel, sqlx::Error>,
        MySqlArguments,
    > {
        sqlx::query_as!(
            PlayerInventorySlotModel,
            "SELECT * FROM player_inventory_slots WHERE inventory_uuid = ?",
            inventory_uuid.to_string(),
        )
    }
    pub fn read_for_player(player_uuid: &Uuid) -> sqlx::query::Map<
        'static,
        sqlx::MySql,
        impl FnMut(sqlx::mysql::MySqlRow) -> Result<PlayerInventoryModel, sqlx::Error>,
        sqlx::mysql::MySqlArguments
    > {
        sqlx::query_as!(
            PlayerInventoryModel,
            "SELECT * FROM players_inventories WHERE player_uuid = ?",
            player_uuid.to_string()
        )
    }
}
impl QueryBuilder for PlayersInventoriesQueryBuilder {
    type Model = PlayerInventoryModel;
    type CreateSchema = CreatePlayerInventorySchema;
    type UpdateSchema = UpdatePlayerInventorySchema;

    fn create_query(item: &Self::CreateSchema) -> Query<'static, MySql, MySqlArguments> {
        sqlx::query!(
            "INSERT INTO players_inventories (uuid, player_uuid, gold) VALUES (?, ?, ?)",
            item.uuid,
            item.player_uuid,
            item.gold,
        )
    }
    fn read_query(uuid: &uuid::Uuid) -> sqlx::query::Map<
        'static,
        sqlx::MySql,
        impl FnMut(sqlx::mysql::MySqlRow) -> Result<Self::Model, sqlx::Error>,
        sqlx::mysql::MySqlArguments
    > {
        sqlx::query_as!(
            Self::Model,
            "SELECT * FROM players_inventories WHERE uuid = ?",
            uuid.to_string(),
        )
    }
    fn list_query() -> sqlx::query::Map<
            'static,
            sqlx::MySql,
            impl FnMut(sqlx::mysql::MySqlRow) -> Result<Self::Model, sqlx::Error>,
            sqlx::mysql::MySqlArguments
        > {
        sqlx::query_as!(
            Self::Model,
            "SELECT * FROM players_inventories",
        )
    }
    fn update_query(uuid: &uuid::Uuid, item: &Self::UpdateSchema) -> sqlx::query::Query<'static, sqlx::MySql, sqlx::mysql::MySqlArguments> {
        sqlx::query!(
            "UPDATE players_inventories SET gold = ? WHERE uuid = ?",
            item.gold,
            uuid.to_string(),
        )
    }
    fn delete_query(uuid: &uuid::Uuid) -> sqlx::query::Query<'static, sqlx::MySql, sqlx::mysql::MySqlArguments> {
        sqlx::query!(
            "DELETE FROM players_inventories WHERE uuid = ?",
            uuid.to_string(),
        )
    }
}

pub struct PlayersInventoriesRepository<'a> {
    db_pool: &'a Pool<MySql>
}
impl<'a> PlayersInventoriesRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }

    async fn fill_slots<'b>(&self, slots_models: Vec<PlayerInventorySlotModel>, trx: &mut Transaction<'b, MySql>) -> Result<Vec<PlayerInventorySlotFinalModel>, RepositoryError> {
        let mut final_slots = vec![];
        for slot in slots_models {
            if let Some(weapon_uuid) = slot.weapon_uuid {
                let weapon_uuid = Uuid::parse_str(&weapon_uuid)?;
                let weapon = WeaponsQueryBuilder::read_query(&weapon_uuid)
                    .fetch_one(&mut **trx)
                    .await?;
                final_slots.push(PlayerInventorySlotFinalModel::new(
                    slot.uuid,
                    slot.inventory_uuid,
                    Some(weapon),
                    None,
                ));
            } else if let Some(protection_uuid) = slot.protection_uuid {
                let protection_uuid = Uuid::parse_str(&protection_uuid)?;
                let protection = ProtectionsQueryBuilder::read_query(&protection_uuid)
                    .fetch_one(&mut **trx)
                    .await?;
                final_slots.push(PlayerInventorySlotFinalModel::new(
                    slot.uuid,
                    slot.inventory_uuid,
                    None,
                    Some(protection),
                ));
            } else {
                eprintln!("[WARN] Unknown slot model: {slot:?}")
            }
        }

        Ok(final_slots)
    }
}

impl<'a> RepositoryCreate<PlayerInventoryFinalModel, CreatePlayerInventorySchema> for PlayersInventoriesRepository<'a> {
    async fn create(&self, item: &CreatePlayerInventorySchema) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        PlayersInventoriesQueryBuilder::create_query(item).execute(self.db_pool).await?;


        let inventory_uuid = Uuid::parse_str(&item.uuid)?;
        let created_inventory = self.read(&inventory_uuid).await?;
        Ok(created_inventory)
    }
}
impl<'a> RepositoryCreateTrx<PlayerInventoryFinalModel, CreatePlayerInventorySchema> for PlayersInventoriesRepository<'a> {
    async fn create_trx<'b>(&self, item: &CreatePlayerInventorySchema, trx: &mut Transaction<'b, MySql>) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        PlayersInventoriesQueryBuilder::create_query(item).execute(&mut **trx).await?;

        let inventory_uuid = Uuid::parse_str(&item.uuid)?;
        let created_inventory = self.read_trx(&inventory_uuid, &mut *trx).await?;
        Ok(created_inventory)
    }
}
impl<'a> RepositoryRead<PlayerInventoryFinalModel> for PlayersInventoriesRepository<'a> {
    async fn read(&self, uuid: &Uuid) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;
        let final_model = self.read_trx(uuid, &mut trx).await?;

        trx.commit().await?;

        Ok(final_model)
    }
}
impl<'a> RepositoryReadTrx<PlayerInventoryFinalModel> for PlayersInventoriesRepository<'a> {
    async fn read_trx<'b>(&self, uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        let model = PlayersInventoriesQueryBuilder::read_query(uuid)
            .fetch_one(&mut **trx)
            .await?;

        let slots_models = PlayersInventoriesQueryBuilder::read_slots_query(uuid)
            .fetch_all(&mut **trx)
            .await?;

        let final_slots = self.fill_slots(slots_models, trx).await?;

        let final_model = PlayerInventoryFinalModel::new(
            model.uuid,
            model.player_uuid,
            model.gold,
            final_slots
        );

        Ok(final_model)
    }
}

impl<'a>RepositoryUpdateTrx<PlayerInventoryFinalModel, UpdatePlayerInventorySchema> for PlayersInventoriesRepository<'a> {
    async fn update_trx<'b>(&self, uuid: &Uuid, item: &UpdatePlayerInventorySchema, trx: &mut Transaction<'b, MySql>) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        sqlx::query!(
            "UPDATE players_inventories SET gold = ? WHERE uuid = ?",
            item.gold,
            uuid.to_string(),
        ).execute(&mut **trx).await?;

        if item.items_to_create.len() > 0 {
            let mut query = SQLXQueryBuilder::new("INSERT into player_inventory_slots (uuid, inventory_uuid, weapon_uuid, protection_uuid)");
            query.push_values(item.items_to_create.iter(), |mut b, value| {
                b
                    .push_bind(value.uuid.clone())
                    .push_bind(value.inventory_uuid.clone())
                    .push_bind(value.weapon_uuid.clone())
                    .push_bind(value.protection_uuid.clone());
            });

            query.build().execute(&mut **trx).await?;
        }

        if item.items_to_delete.len() > 0 {
            let mut query: SQLXQueryBuilder<MySql> = SQLXQueryBuilder::new("DELETE FROM player_inventory_slots WHERE uuid IN (");
            let mut separated = query.separated(", ");
            for slot in item.items_to_delete.iter() {
                separated.push_bind(slot.to_string());
            }
            separated.push_unseparated(")");

            query.build().execute(&mut **trx).await?;
        }

        let updated_inventory = self.read_trx(&uuid, trx).await?;
        
        Ok(updated_inventory)
    }
}

impl <'a> RepositorySearchTrx<PlayerInventoriesSearchParams> for PlayersInventoriesRepository<'a> {
    async fn search_trx<'b>(&self, search_params: &PlayerInventoriesSearchParams, trx: &mut Transaction<'b, MySql>) -> Result<Vec<Uuid>, RepositoryError> {
        println!("[DEBUG][PlayersInventoriesRepository.search_trx] Called with params: {search_params:?}");
        if !search_params.has_filters() {
            eprintln!("[WARN][PlayerInventoriesSearchParams.search_trx] search_params has no filters.");
            return Ok(vec![]);
        }
        let mut query: SQLXQueryBuilder<MySql> = SQLXQueryBuilder::new("SELECT (uuid) FROM players_inventories");
        if !search_params.player_uuids.is_empty() {
            query.push(" WHERE player_uuid IN (");
            let mut separated = query.separated(", ");
            for uuid in search_params.player_uuids.iter() {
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