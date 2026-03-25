use sqlx::{PgPool, Postgres, Transaction};
use tracing::error;

use crate::models::api::ApiError;

/// Begin a sqlx::Transaction<Postgres> transaction
pub async fn begin_transaction(
    pool: &PgPool,
) -> Result<sqlx::Transaction<'static, Postgres>, ApiError> {
    pool.begin().await.map_err(|err| {
        error!("{}", err);
        ApiError::InternalServerError
    })
}

/// Commit a sqlx::Transaction<Postgres> transaction
pub async fn commit_transaction(tx: Transaction<'static, Postgres>) -> Result<(), ApiError> {
    tx.commit().await.map_err(|err| {
        error!("{}", err);
        ApiError::InternalServerError
    })
}
