mod config;
mod server;

use tracing::info;
use config::ServerConfig;
use server::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load configuration from environment variables or use defaults
    let config = ServerConfig::from_env();

    info!("Starting Performance Test Assistant");
    info!("Configuration: {:?}", config);
    info!("HTTP server will listen on: http://{}", config.http_addr());
    info!("HTTPS server will listen on: https://{}", config.https_addr());
    info!("TLS certificates: {} (cert), {} (key)", config.cert_path, config.key_path);

    // Create and run the server
    let server = Server::new(config);
    server.run().await
}
