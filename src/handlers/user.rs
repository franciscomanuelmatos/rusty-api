use std::sync::Arc;

use crate::{
    models::{
        api::{ApiError, ApiResult, AppState},
        user::{CreateUser, User},
    },
    pubsub::rabbit::RabbitTopic,
    tools::db::{begin_transaction, commit_transaction},
};
use axum::{extract::State, Json};

use sqlx::Postgres;
use tracing::{error, warn};

/// Handler to create a new user.
pub async fn create_user(
    State(app_state): State<Arc<AppState>>,
    Json(user): Json<CreateUser>,
) -> Result<ApiResult<User>, ApiError> {
    let mut tx = begin_transaction(&app_state.pgpool).await?;

    let result = sqlx::query_as::<Postgres, User>(
        "INSERT INTO users (username) VALUES($1) RETURNING id, username",
    )
    .bind(&user.username)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|err| {
        error!("{}", err);
        ApiError::InternalServerError
    })?;

    commit_transaction(tx).await?;

    if let Some(created_user) = result {
        let locked_rabbit_conn = app_state.rabbit_conn.lock();

        if let Ok(mut conn) = locked_rabbit_conn {
            let result = conn.send_message(RabbitTopic::EVENTS, "Created user");

            if let Err(error) = result {
                warn!("{}", error);
                Ok(ApiResult::Created(created_user))
            } else {
                Ok(ApiResult::Created(created_user))
            }
        } else {
            warn!("Could not get lock to rabbit connection");
            Ok(ApiResult::Created(created_user))
        }
    } else {
        error!("Something happened when creating the user!");
        Err(ApiError::InternalServerError)
    }
}

/// Handler to fetch all users from the DB.
pub async fn get_all_users(
    State(app_state): State<Arc<AppState>>,
) -> Result<ApiResult<Vec<User>>, ApiError> {
    let users = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&app_state.pgpool)
        .await
        .map_err(|err| {
            error!("{}", err);
            ApiError::InternalServerError
        })?;

    Ok(ApiResult::Ok(users))
}
