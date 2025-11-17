use std::env;
use std::net::SocketAddr;

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub http_port: u16,
    pub https_port: u16,
    pub cert_path: String,
    pub key_path: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            http_port: 3030,
            https_port: 3443,
            cert_path: "cert.pem".to_string(),
            key_path: "key.pem".to_string(),
        }
    }
}

impl ServerConfig {
    pub fn from_env() -> Self {
        let mut config = Self::default();

        if let Ok(port) = env::var("HTTP_PORT") {
            if let Ok(port) = port.parse::<u16>() {
                config.http_port = port;
            }
        }

        if let Ok(port) = env::var("HTTPS_PORT") {
            if let Ok(port) = port.parse::<u16>() {
                config.https_port = port;
            }
        }

        if let Ok(path) = env::var("CERT_PATH") {
            config.cert_path = path;
        }

        if let Ok(path) = env::var("KEY_PATH") {
            config.key_path = path;
        }

        config
    }

    pub fn http_addr(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.http_port))
    }

    pub fn https_addr(&self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.https_port))
    }
}