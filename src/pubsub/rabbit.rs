use amiquip::{Connection, Exchange, Publish};

/// topics
pub enum RabbitTopic {
    /// "events" topic
    EVENTS,
}

impl RabbitTopic {
    /// get topic name as &str
    pub fn get_name(self) -> &'static str {
        match self {
            Self::EVENTS => "events",
        }
    }
}

/// struct
pub struct RabbitConnection {
    connection: Connection,
}

impl RabbitConnection {
    /// constructor
    pub fn new() -> Self {
        let connection = Connection::insecure_open("amqp://guest:guest@rabbitmq:5672")
            .expect("Could not connect to RabbitMQ");
        Self { connection }
    }
}

impl Default for RabbitConnection {
    fn default() -> Self {
        Self::new()
    }
}

impl RabbitConnection {
    /// send message to selected topic
    pub fn send_message(&mut self, topic: RabbitTopic, msg: &str) -> Result<(), amiquip::Error> {
        let channel = self.connection.open_channel(None)?;
        // Get a handle to the direct exchange on our channel.
        let exchange = Exchange::direct(&channel);

        // Publish a message to the "hello" queue.
        exchange.publish(Publish::new(msg.as_bytes(), topic.get_name()))
    }
}
