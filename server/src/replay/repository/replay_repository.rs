use std::collections::HashMap;

use sqlx::{MySql, Pool};
use uuid::Uuid;

use crate::repository::{sql_repository::tournaments_warriors::TournamentWarriorModel, RepositoryError};

pub struct ReplaysRepository<'a> {
    db_pool: &'a Pool<MySql>,
}
impl<'a> ReplaysRepository<'a> {
    pub fn new(db_pool: &'a Pool<MySql>) -> Self {
        Self { db_pool }
    }
    pub async  fn list_for_player(&self, player_uuid: &Uuid) -> Result<HashMap<Uuid, Vec<Uuid>>, RepositoryError> {
        let query = sqlx::query_as!(
            TournamentWarriorModel,
            "SELECT tournaments_warriors.* FROM tournaments_warriors \
            INNER JOIN tournaments ON tournaments.uuid = tournaments_warriors.tournament_uuid \
            WHERE \
                tournaments.started_at IS NOT NULL
                AND tournaments_warriors.player_uuid = ?;",
            player_uuid.to_string(),
        );

        let result = query.fetch_all(self.db_pool).await?;
        let mut map = HashMap::new();

        for item in result.into_iter() {
            let tournament_uuid = Uuid::parse_str(&item.tournament_uuid)?;
            let warrior_uuid = Uuid::parse_str(&item.warrior_uuid)?;
            if map.contains_key(&tournament_uuid) {
                let warriors: &mut Vec<Uuid> = map.get_mut(&tournament_uuid).unwrap();
                warriors.push(warrior_uuid);
            } else {
                map.insert(tournament_uuid, vec![warrior_uuid]);
            }
        }

        Ok(map)
    }
}