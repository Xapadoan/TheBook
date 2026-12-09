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
pub trait RepositoryUpdateTrx<T, K> {
    fn update_trx<'a>(&self, uuid: &Uuid, item: &K, trx: &mut Transaction<'a, MySql>) -> impl Future<Output = Result<T, RepositoryError>> + Send;
}

pub trait RepositorySearchTrx<T> {
    fn search_trx<'a>(&self, search_params: &T, trx: &mut Transaction<'a, MySql>) -> impl Future<Output = Result<Vec<Uuid>, RepositoryError>> + Send;
}

pub trait RepositoryDeleteTrx {
    fn delete_trx<'a>(&self, uuid: &Uuid, trx: &mut Transaction<'a, MySql>) -> impl Future<Output = Result<(), RepositoryError>> + Send;
}

pub trait TrxRepository:
    RepositoryUpdateTrx<Self::Model, Self::UpdateSchema> +
    RepositoryCreateTrx<Self::Model, Self::CreateSchema> +
    RepositoryReadTrx<Self::Model> +
    RepositorySearchTrx<Self::SearchParams> +
    RepositoryDeleteTrx
{
    type Model;
    type CreateSchema;
    type UpdateSchema;
    type SearchParams;
}