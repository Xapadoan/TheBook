use std::collections::HashMap;

use sqlx::{MySql, Pool, Transaction};
use uuid::Uuid;

use crate::repository::{
    RepositoryCreate, RepositoryError, sql_repository::{
        RepositoryReadTrx, RepositoryUpdateTrx, warriors::{UpdateWarriorSchema, WarriorsRepository}
    }
};

use super::{CreateTournamentWarriorSchema, TournamentWarriorModel};

pub struct TournamentsWarriorsRepository<'a> {
    db_pool: &'a Pool<MySql>,
}
impl<'a> TournamentsWarriorsRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }

    pub async fn list_contestants<'b>(&self, tournament_uuid: &Uuid, trx: &mut Transaction<'b, MySql>) -> Result<HashMap<Uuid, Vec<Uuid>>, RepositoryError> {
        let contestants = sqlx::query_as!(
            TournamentWarriorModel,
            "SELECT * FROM tournaments_warriors WHERE tournament_uuid = ?",
            tournament_uuid.to_string()
        )
            .fetch_all(&mut **trx)
            .await?;

        let mut map = HashMap::new();
        for contestant in contestants {
            let player_uuid = Uuid::parse_str(&contestant.player_uuid);
            if let Err (e) = player_uuid {
                return Err(RepositoryError::from(e))
            }
            let player_uuid = player_uuid?;

            let warrior_uuid = Uuid::parse_str(&contestant.warrior_uuid);
            if let Err (e) = warrior_uuid {
                return Err(RepositoryError::from(e))
            }
            let warrior_uuid = warrior_uuid?;

            if !map.contains_key(&player_uuid) {
                map.insert(player_uuid, vec![warrior_uuid]);
            } else {
                map.get_mut(&player_uuid).unwrap().push(warrior_uuid);
            }
        }

        Ok(map)
    }
}
impl<'a> RepositoryCreate<TournamentWarriorModel, CreateTournamentWarriorSchema> for TournamentsWarriorsRepository<'a> {
    async fn create(&self, item: &CreateTournamentWarriorSchema) -> Result<TournamentWarriorModel, RepositoryError> {
        let mut trx = self.db_pool.begin().await?;

        let existing_entry = sqlx::query_as!(
            TournamentWarriorModel,
            "SELECT * FROM tournaments_warriors WHERE \
                tournament_uuid = ? \
                AND player_uuid = ? \
                AND warrior_uuid = ? \
            LIMIT 1",
            item.tournament_uuid.to_string(),
            item.player_uuid.to_string(),
            item.warrior_uuid.to_string(),
        )
            .fetch_optional(&mut *trx)
            .await?;

        let returned_entry = match existing_entry {
            Some(entry) => entry,
            None => {
                let warriors_repo = WarriorsRepository::new(self.db_pool);
                let model = warriors_repo.read_trx(&item.warrior_uuid, &mut trx).await?;
                let warrior_update_schema = UpdateWarriorSchema::new(
                    model.warrior_model.current_health,
                    model.warrior_model.max_health,
                    Some(item.tournament_uuid.to_string()),
                    model.warrior_model.nat_attack,
                    model.warrior_model.nat_parry,
                    model.warrior_model.nat_courage,
                    model.warrior_model.nat_dexterity,
                    model.warrior_model.nat_strength,
                    model.warrior_model.last_passive_heal,
                    model.warrior_model.experience,
                    model.warrior_model.level,
                    model.warrior_model.weapon_uuid,
                );
                // TODO: This is weird, why is there a column in warriors table when there is a specific table.
                warriors_repo.update_trx(&item.warrior_uuid, &warrior_update_schema, &mut trx).await?;
                sqlx::query!(
                    "INSERT INTO tournaments_warriors (\
                        uuid,\
                        tournament_uuid,\
                        player_uuid,\
                        warrior_uuid\
                    ) VALUES (?, ?, ?, ?)",
                    item.uuid.to_string(),
                    item.tournament_uuid.to_string(),
                    item.player_uuid.to_string(),
                    item.warrior_uuid.to_string(),
                )
                    .execute(&mut *trx)
                    .await?;

                let created_entry = sqlx::query_as!(
                    TournamentWarriorModel,
                    "SELECT * FROM tournaments_warriors WHERE uuid = ? LIMIT 1",
                    item.uuid.to_string(),
                )
                    .fetch_one(&mut *trx)
                    .await?;

                created_entry
            }
        };

        trx.commit().await?;
        Ok(returned_entry)
    }
}
