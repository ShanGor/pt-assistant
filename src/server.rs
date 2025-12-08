use std::fs::File;
use std::io::Read;
use axum::{
    extract::Request,
    http::{StatusCode, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
    body::Bytes,
    middleware,
};
use axum_server::tls_rustls::RustlsConfig;
use tracing::{info, warn, debug};
use crate::config::ServerConfig;

pub struct Server {
    config: ServerConfig,
}

impl Server {
    pub fn new(config: ServerConfig) -> Self {
        Self { config }
    }

    async fn echo_size_endpoint(
        _headers: HeaderMap,
        body: Bytes,
    ) -> Result<Response, StatusCode> {
        // Convert bytes to string
        let input = String::from_utf8_lossy(&body);

        // Process the input (equivalent to Java code: input + "." + input.length())
        let result = format!("{}.{}", input, input.len());

        debug!("Processed request: input length = {}", input.len());

        Ok(result.into_response())
    }

    async fn health_endpoint() -> impl IntoResponse {
        StatusCode::OK
    }

    fn create_app() -> Router {
        Router::new()
            .route("/echo.size", post(Self::echo_size_endpoint))
            .route("/health", get(Self::health_endpoint))
            .layer(middleware::from_fn(log_request))
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error>> {
        // Clone config for use in async blocks
        let config = self.config.clone();
        let http_addr = config.http_addr();
        let https_addr = config.https_addr();

        // Try to load TLS certificates first
        let tls_config = match self.load_tls_config() {
            Ok(()) => {
                info!("TLS certificates verified, HTTPS will be available");
                match RustlsConfig::from_pem_file(&config.cert_path, &config.key_path).await {
                    Ok(rustls_config) => Some(rustls_config),
                    Err(e) => {
                        warn!("Failed to load TLS configuration: {}. Only HTTP will be available.", e);
                        None
                    }
                }
            }
            Err(e) => {
                warn!("Failed to load TLS certificates: {}. Only HTTP will be available.", e);
                warn!("To enable HTTPS, ensure certificate files exist at: {} and {}",
                      config.cert_path, config.key_path);
                None
            }
        };

        // Create app for both servers
        let app = Self::create_app();

        // Start HTTP server
        info!("Starting HTTP server on http://{}", http_addr);
        let http_app = app.clone();
        let http_server = tokio::spawn(async move {
            axum_server::bind(http_addr)
                .serve(http_app.into_make_service())
                .await
        });

        // Start HTTPS server if TLS is available
        if let Some(rustls_config) = tls_config {
            info!("Starting HTTPS server on https://{}", https_addr);
            let https_server = tokio::spawn(async move {
                axum_server::bind_rustls(https_addr, rustls_config)
                    .serve(app.into_make_service())
                    .await
            });

            // Wait for both servers
            let (http_result, https_result) = tokio::try_join!(http_server, https_server)?;
            info!("HTTP server stopped: {:?}", http_result);
            info!("HTTPS server stopped: {:?}", https_result);
        } else {
            // Only HTTP server
            let http_result = http_server.await??;
            info!("HTTP server stopped: {:?}", http_result);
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

async fn log_request(
    req: Request,
    next: axum::middleware::Next,
) -> Result<Response, StatusCode> {
    let method = req.method().clone();
    let uri = req.uri().clone();
    let start = std::time::Instant::now();

    let response = next.run(req).await;

    let duration = start.elapsed();
    debug!(
        "api: {} {} {} {:?}",
        method,
        uri,
        response.status(),
        duration
    );

    Ok(response)
}
