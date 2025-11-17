use std::convert::Infallible;
use std::fs::File;
use std::io::Read;
use warp::Filter;
use tracing::{info, warn};
use crate::config::ServerConfig;

pub struct Server {
    config: ServerConfig,
}

impl Server {
    pub fn new(config: ServerConfig) -> Self {
        Self { config }
    }

    pub fn create_test_route() -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
        warp::path("test")
            .and(warp::post())
            .and(warp::header::<String>("content-type"))
            .and(warp::body::bytes())
            .and_then(|content_type: String, body: bytes::Bytes| async move {
                // Check if content type is text/plain
                if content_type.to_lowercase() != "text/plain" {
                    return Ok::<_, Infallible>(
                        warp::reply::with_status(
                            "Unsupported Media Type".to_string(),
                            warp::http::StatusCode::UNSUPPORTED_MEDIA_TYPE,
                        )
                    );
                }

                // Convert bytes to string
                let input = String::from_utf8_lossy(&body);

                // Process the input (equivalent to Java code: input + "." + input.length())
                let result = format!("{}.{}", input, input.len());

                info!("Processed request: input length = {}", input.len());

                Ok::<_, Infallible>(
                    warp::reply::with_status(
                        result,
                        warp::http::StatusCode::OK,
                    )
                )
            })
            .map(|reply| {
                warp::reply::with_header(reply, "content-type", "text/plain")
            })
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        let test_route = Self::create_test_route();
        let routes = test_route.with(warp::log("api"));

        // Clone config for use in async blocks
        let config = self.config.clone();
        let http_addr = config.http_addr();
        let https_addr = config.https_addr();

        info!("Starting HTTP server on http://{}", http_addr);
        let routes_http = routes.clone();
        let http_server = tokio::spawn(async move {
            warp::serve(routes_http)
                .run(http_addr)
                .await;
        });

        // HTTPS server
        info!("Starting HTTPS server on https://{}", https_addr);

        // Try to load TLS certificates
        match self.load_tls_config() {
            Ok(()) => {
                info!("TLS certificates loaded successfully, starting HTTPS server");
                let cert_path = config.cert_path.clone();
                let key_path = config.key_path.clone();
                let https_server = tokio::spawn(async move {
                    warp::serve(routes)
                        .tls()
                        .cert_path(&cert_path)
                        .key_path(&key_path)
                        .run(https_addr)
                        .await;
                });

                // Wait for both servers
                tokio::try_join!(http_server, https_server)?;
            }
            Err(e) => {
                warn!("Failed to load TLS certificates: {}. HTTPS server not started.", e);
                warn!("To enable HTTPS, ensure certificate files exist at: {} and {}",
                      self.config.cert_path, self.config.key_path);

                // Only run HTTP server
                http_server.await?;
            }
        }

        Ok(())
    }

    fn load_tls_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Try to read certificate files to verify they exist and are readable
        let mut cert_file = File::open(&self.config.cert_path)?;
        let mut key_file = File::open(&self.config.key_path)?;

        let mut cert_content = String::new();
        let mut key_content = String::new();

        cert_file.read_to_string(&mut cert_content)?;
        key_file.read_to_string(&mut key_content)?;

        if cert_content.is_empty() || key_content.is_empty() {
            return Err("Certificate or key file is empty".into());
        }

        info!("TLS certificates verified from: {} and {}",
              self.config.cert_path, self.config.key_path);
        Ok(())
    }
}