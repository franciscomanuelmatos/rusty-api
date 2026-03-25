use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Request body for creating a new user.
#[derive(Deserialize)]
pub struct CreateUser {
    /// unique username for creating a new user.
    pub username: String,
}

/// DB model for User.
#[derive(Serialize, FromRow)]
pub struct User {
    /// DB id.
    pub id: i32,
    /// Username of the user. Must be unique.
    pub username: String,
}
