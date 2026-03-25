use amiquip::{Connection, ConsumerMessage, ConsumerOptions, QueueDeclareOptions};
use mongodb::{options::ClientOptions, Client};
use rusty_api::{handlers::events::create_event, pubsub::rabbit::RabbitTopic};
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> Result<(), amiquip::Error> {
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    // Parse a connection string into an options struct.
    let client_options = ClientOptions::parse("mongodb://root:root@mongo:27017")
        .await
        .expect("Could not connect to mongodb");

    // Get a handle to the deployment.
    let client = Client::with_options(client_options).expect("Could not connect to mongodb");

    // Get a handle to a database.
    let db = client.database("mydb");

    // Open connection.
    let mut connection = Connection::insecure_open("amqp://guest:guest@rabbitmq:5672")?;

    // Open a channel - None says let the library choose the channel ID.
    let channel = connection.open_channel(None)?;

    // Declare the "hello" queue.
    let queue = channel.queue_declare(
        RabbitTopic::EVENTS.get_name(),
        QueueDeclareOptions::default(),
    )?;

    // Start a consumer.
    let consumer = queue.consume(ConsumerOptions::default())?;
    info!("Waiting for messages. Press Ctrl-C to exit.");

    for (i, message) in consumer.receiver().iter().enumerate() {
        match message {
            ConsumerMessage::Delivery(delivery) => {
                let body = String::from_utf8_lossy(&delivery.body);
                info!("({:>3}) Received [{}]", i, body);
                let result = create_event(&db, &body).await;
                if result.is_err() {
                    error!("Could not create event");
                }

                consumer.ack(delivery)?;
            }
            other => {
                info!("Consumer ended: {:?}", other);
                break;
            }
        }
    }

    connection.close()
}
