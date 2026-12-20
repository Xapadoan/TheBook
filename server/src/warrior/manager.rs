use std::{error::Error, fmt::Display};
use sqlx::{MySql, Transaction};
use uuid::Uuid;

use shared::health::MutablePassiveHealing;
use shared::unique_entity::UniqueEntity;
use shared::warrior::Warrior;

use crate::repository::{
    RepositoryError,
    sql_repository::{
        RepositoryReadTrx,
        RepositoryUpdateTrx,
        warriors::{UpdateWarriorSchema, WarriorFinalModel}
    }
};

pub struct WarriorManager<'a, T>
where T: RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>
{
    repo: &'a T,
}

impl<'a, T> WarriorManager<'a, T>
where T:
    RepositoryReadTrx<WarriorFinalModel> +
    RepositoryUpdateTrx<WarriorFinalModel, UpdateWarriorSchema>
{
    pub fn new(repo: &'a T) -> Self {
        Self { repo }
    }
    pub async fn apply_passive_healing(&self, warrior_uuids: &[Uuid], trx: &mut Transaction<'a, MySql>) -> Result<Vec<Warrior>, WarriorManagerError> {
        let mut models: Vec<Warrior> = vec![];
        for uuid in warrior_uuids {
            let warrior_model = self.repo.read_trx(uuid, trx).await?;
            let warrior = Warrior::try_from(warrior_model);
            if let Err(err) = warrior {
                return Err(WarriorManagerError::new(&format!("Invalid warrior model {uuid}:\n{err:?}")));
            }
            let mut warrior = warrior.unwrap();
            warrior.passive_heal();
            let model = self.repo.update_trx(&warrior.uuid().clone(), &UpdateWarriorSchema::from(&warrior), trx).await?;
            let warrior = Warrior::try_from(model);
            if let Err(err) = warrior {
                return Err(WarriorManagerError::new(&format!("Invalid warrior model {uuid}:\n{err:?}")));
            }
            models.push(warrior.unwrap())
        }
        Ok(models)
    }
}

#[derive(Debug)]
pub struct WarriorManagerError {
    message: String,
}

impl WarriorManagerError {
    pub fn new(message: &str) -> Self {
        Self { message: format!("Warrior Manager Error:\n{message}") }
    }
}

impl Display for WarriorManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl Error for WarriorManagerError {}

impl From<RepositoryError> for WarriorManagerError {
    fn from(value: RepositoryError) -> Self {
        Self::new(&format!("Repository Error:\n{value}"))
    }
}
