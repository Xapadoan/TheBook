use sqlx::{
    Execute, MySql, Pool, Transaction, mysql::{MySqlArguments, MySqlRow}, query::{Map, Query}, query_builder::QueryBuilder as SQLXQueryBuilder
};
use uuid::Uuid;

use crate::repository::{
    sql_repository::{
        protections::ProtectionsQueryBuilder, trx_repository::{RepositoryCreateTrx, RepositoryReadTrx}, weapons::WeaponsQueryBuilder, QueryBuilder
    },
    RepositoryCreate,
    RepositoryError,
    RepositoryRead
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
    pub async fn read_for_player(&self, player_uuid: &Uuid) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Begin Transaction for player {}", player_uuid);
        let mut trx = self.db_pool.begin().await?;
        let model = PlayersInventoriesQueryBuilder::read_for_player(player_uuid)
            .fetch_one(&mut *trx)
            .await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Found inventory model {:?} for player {player_uuid}", model);

        let inventory_uuid = Uuid::parse_str(&model.uuid)?;
        let slots = PlayersInventoriesQueryBuilder::read_slots_query(&inventory_uuid)
            .fetch_all(&mut *trx)
            .await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Found slots models for player {player_uuid}");

        let final_slots = self.fill_slots(slots, &mut trx).await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Filled slots for player {player_uuid}");

        trx.commit().await?;
        
        let final_model = PlayerInventoryFinalModel::new(
            model.uuid,
            model.player_uuid,
            model.gold,
            final_slots
        );
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Converted inventory into usable model for player {player_uuid}");

        Ok(final_model)
    }
    pub async fn read_for_player_trx<'b>(&self, player_uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Begin Transaction for player {}", player_uuid);
        let model = PlayersInventoriesQueryBuilder::read_for_player(player_uuid)
            .fetch_one(&mut **trx)
            .await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Found inventory model {:?} for player {player_uuid}", model);

        let inventory_uuid = Uuid::parse_str(&model.uuid)?;
        let slots = PlayersInventoriesQueryBuilder::read_slots_query(&inventory_uuid)
            .fetch_all(&mut **trx)
            .await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Found slots models for player {player_uuid}");

        let final_slots = self.fill_slots(slots, &mut *trx).await?;
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Filled slots for player {player_uuid}");
        
        let final_model = PlayerInventoryFinalModel::new(
            model.uuid,
            model.player_uuid,
            model.gold,
            final_slots
        );
        eprintln!("[DEBUG][PlayersInventoriesRepository.read_for_player] Converted inventory into usable model for player {player_uuid}");

        Ok(final_model)
    }
    pub async fn update_for_player(&self, player_uuid: &Uuid, item: UpdatePlayerInventorySchema) -> Result<PlayerInventoryFinalModel, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        PlayersInventoriesQueryBuilder::update_player_gold_query(player_uuid, item.gold)
            .execute(&mut * trx)
            .await?;

        if item.items_to_create.len() > 0 {
            let mut query = SQLXQueryBuilder::new("INSERT into player_inventory_slots (uuid, inventory_uuid, weapon_uuid, protection_uuid)");
            query.push_values(item.items_to_create.into_iter(), |mut b, value| {
                b.push_bind(value.uuid)
                    .push_bind(value.inventory_uuid)
                    .push_bind(value.weapon_uuid)
                    .push_bind(value.protection_uuid);
            });

            query.build().execute(&mut * trx).await?;
        }

        if item.items_to_delete.len() > 0 {
            let mut query: SQLXQueryBuilder<MySql> = SQLXQueryBuilder::new("DELETE FROM player_inventory_slots WHERE uuid IN (");
            let mut separated = query.separated(", ");
            for slot in item.items_to_delete.into_iter() {
                println!("[==] {slot}");
                separated.push_bind(slot.to_string());
            }
            separated.push_unseparated(")");

            let q = query.build();
            println!("Query: {}", q.sql());
            q.execute(&mut *trx).await?;
        }
        trx.commit().await?;

        let updated_inventory = self.read_for_player(player_uuid).await?;
        Ok(updated_inventory)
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