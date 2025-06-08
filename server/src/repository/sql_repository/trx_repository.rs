use std::future::Future;

use sqlx::{MySql, Transaction};
use uuid::Uuid;

use crate::repository::RepositoryError;

pub trait RepositoryCreateTrx<T, K> {
    fn create_trx<'a>(&self, item: &K, trx: &mut Transaction<'a, MySql>) -> impl Future<Output = Result<T, RepositoryError>> + Send;
}
pub trait RepositoryReadTrx<T> {
    fn read_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> impl Future<Output = Result<T, RepositoryError>> + Send;
}
pub trait TrxRepository:
    RepositoryCreateTrx<Self::Model, Self::CreateSchema> +
    RepositoryReadTrx<Self::Model>
{
    type Model;
    type CreateSchema;
    type UpdateSchema;

    async fn list_trx<'a>(&self, trx: Transaction<'a, MySql>) -> Result<Vec<Self::Model>, RepositoryError>;
    async fn update_trx<'a>(&mut self, uuid: &Uuid, item: &Self::UpdateSchema, trx: Transaction<'a, MySql>) -> Result<Self::Model, RepositoryError>;
    async fn delete_trx<'a>(&mut self, uuid: &Uuid, trx: Transaction<'a, MySql>) -> Result<(), RepositoryError>;
}