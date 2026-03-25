use axum::{
    routing::{get, post},
    Router,
};
use mongodb::{options::ClientOptions, Client};
use sqlx::{migrate::Migrator, postgres::PgPoolOptions};

use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};
use tracing::{info, Level, error};
use tracing_subscriber::FmtSubscriber;

use rusty_api::{
    handlers::{
        events::get_all_events,
        user::{create_user, get_all_users},
    },
    models::api::AppState,
    pubsub::rabbit::RabbitConnection,
};

static MIGRATOR: Migrator = sqlx::migrate!();

#[tokio::main]
async fn main() {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgresql://postgres:postgres@postgres:5432/test")
        .await
        .expect("Could not connect to DB");

    MIGRATOR
        .run(&pool)
        .await
        .expect("Could not run migrations!");

    let rabbit_conn = RabbitConnection::new();

    // Parse a connection string into an options struct.
    let client_options = ClientOptions::parse("mongodb://root:root@mongo:27017")
        .await
        .expect("Could not connect to mongodb");

    // Get a handle to the deployment.
    let client = Client::with_options(client_options).expect("Could not connect to mongodb");

    // Get a handle to a database.
    let db = client.database("mydb");

    let shared_state = Arc::new(AppState {
        pgpool: pool,
        rabbit_conn: Mutex::new(rabbit_conn),
        mongo_conn: db,
    });

    let app = Router::new()
        .route("/users", get(get_all_users))
        .route("/users", post(create_user))
        .route("/events", get(get_all_events))
        .with_state(shared_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));

    info!("listening on address {}", addr);

    let server = axum::Server::bind(&addr)
        .serve(app.into_make_service());

    if let Err(err) = server.await {
        error!("server error: {}", err);
    }
}
