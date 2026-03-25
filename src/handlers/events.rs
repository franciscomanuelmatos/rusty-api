use std::sync::Arc;

use crate::models::{
    api::{ApiError, ApiResult, AppState},
    events::Event,
};
use axum::extract::State;
use futures::{TryFutureExt, TryStreamExt};
use mongodb::{
    bson::{doc, DateTime},
    results::InsertOneResult,
    Database,
};
use tracing::error;

/// Handler to fetch all users from the DB.
pub async fn get_all_events(
    State(app_state): State<Arc<AppState>>,
) -> Result<ApiResult<Vec<Event>>, ApiError> {
    let collection = &app_state.mongo_conn.collection("events");

    let cursor = collection
        .find(doc! {}, None)
        .map_err(|err| {
            error!("{}", err);
            ApiError::InternalServerError
        })
        .await?;

    let events: Vec<Event> = cursor
        .try_collect()
        .map_err(|err| {
            error!("{}", err);
            ApiError::InternalServerError
        })
        .await?;

    Ok(ApiResult::Ok(events))
}

/// Handler to create a new event.
pub async fn create_event(
    db: &Database,
    message: &str,
) -> Result<InsertOneResult, mongodb::error::Error> {
    let collection = db.collection::<Event>("events");

    let event = Event {
        event: message.to_owned(),
        timestamp: DateTime::now(),
    };

    collection.insert_one(event, None).await
}
