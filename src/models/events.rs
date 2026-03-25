use mongodb::bson::DateTime;
use serde::{Deserialize, Serialize};

/// event entity
#[derive(Serialize, Deserialize)]
pub struct Event {
    /// event description
    pub event: String,

    /// timestamp
    pub timestamp: DateTime,
}
