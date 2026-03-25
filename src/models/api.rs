use std::sync::Mutex;

use axum::{http::StatusCode, response::IntoResponse, Json};
use mongodb::Database;
use serde::Serialize;
use serde_json::json;
use sqlx::{Pool, Postgres};

use crate::pubsub::rabbit::RabbitConnection;

/// Used for API error responses.
pub enum ApiError {
    /// 400 BAD REQUEST
    BadRequest(String),
    /// 500 INTERNAL SERVER ERROR
    InternalServerError,
    /// 404 NOT FOUND
    NotFound(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, err_msg) = match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            Self::InternalServerError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "An error occurred".to_owned(),
            ),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
        };

        (status, Json(json!({ "error": err_msg }))).into_response()
    }
}

/// Used for API successful responses.
pub enum ApiResult<T>
where
    T: Serialize,
{
    /// 200 OK response
    Ok(T),
    /// 201 CREATED response
    Created(T),
}

impl<T> IntoResponse for ApiResult<T>
where
    T: Serialize,
{
    fn into_response(self) -> axum::response::Response {
        let (status, value) = match self {
            Self::Ok(val) => (StatusCode::OK, val),
            Self::Created(val) => (StatusCode::CREATED, val),
        };

        (status, Json(value)).into_response()
    }
}

/// Contains global app state and utilities
pub struct AppState {
    /// Postgres connection pool
    pub pgpool: Pool<Postgres>,
    /// RabbitMQ connection
    pub rabbit_conn: Mutex<RabbitConnection>,
    /// mongo connection
    pub mongo_conn: Database,
}
