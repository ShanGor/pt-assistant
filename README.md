# Performance Test Assistant

A simple HTTP/HTTPS server written in Rust that provides an API equivalent to the Java Spring Boot controller shown below:

```java
@RestController
public class MainController {
    @PostMapping(value = "/echo.size", consumes = "text/plain", produces = "text/plain")
    public String forPerformanceTest(@RequestBody String input) {
        return input + "." +  input.length();
    }
}
```

## Features

- HTTP server (default port 3030)
- HTTPS server (default port 3443, requires TLS certificates)
- Single POST endpoint `/echo.size` that accepts `text/plain` requests
- Request logging with tracing
- Automatic self-signed certificate generation
- Configurable ports and certificate paths via environment variables
- Built with **Axum** 0.8.7 - modern, high-performance web framework
- Future-proof with active maintenance and TLS support

## API Endpoint

### POST /test

**Request:**
- Method: POST
- Path: `/test`
- Content-Type: `text/plain`
- Body: Any plain text

**Response:**
- Content-Type: `text/plain`
- Body: `{input}.{length_of_input}`
- Status: 200 OK

**Example:**
```bash
curl -X POST http://localhost:3030/test \
  -H "Content-Type: text/plain" \
  -d "Hello World"
```

Response: `Hello World.11`

## Getting Started

### Prerequisites

- Rust (latest stable version)
- OpenSSL (for certificate generation)

### Installation

1. Clone or navigate to the project directory
2. Build the project:
   ```bash
   cargo build --release
   ```

### Configuration

The server supports configuration through environment variables:

| Variable | Default | Description |
|----------|---------|-------------|
| `HTTP_PORT` | 3030 | HTTP server port |
| `HTTPS_PORT` | 3443 | HTTPS server port |
| `CERT_PATH` | `cert.pem` | Path to TLS certificate file |
| `KEY_PATH` | `key.pem` | Path to TLS private key file |

### Running the Server

1. **Generate TLS certificates** (for HTTPS support):
   ```bash
   ./generate_certs.sh
   ```

2. **Run with default configuration**:
   ```bash
   export RUST_LOG=info
   cargo run --release
   ```
   - HTTP server on `http://localhost:3030`
   - HTTPS server on `https://localhost:3443` (if certificates are available)

3. **Run with custom configuration**:
   ```bash
   HTTP_PORT=8080 HTTPS_PORT=8443 cargo run --release
   ```
   - HTTP server on `http://localhost:8080`
   - HTTPS server on `https://localhost:8443`

4. **Run with custom certificate paths**:
   ```bash
   HTTP_PORT=9000 HTTPS_PORT=9443 CERT_PATH=certs/custom.pem KEY_PATH=certs/custom-key.pem cargo run --release
   ```

### Testing

Test with HTTP:
```bash
curl -X POST http://localhost:3030/test \
  -H "Content-Type: text/plain" \
  -d "test message"
```

Test with HTTPS (ignore self-signed certificate warning):
```bash
curl -k -X POST https://localhost:3443/test \
  -H "Content-Type: text/plain" \
  -d "test message"
```

## Project Structure

```
performance-test-assistant/
├── src/
│   ├── main.rs              # Application entry point and configuration setup
│   ├── config.rs            # Configuration management
│   └── server.rs            # Server logic and route handling
├── Cargo.toml               # Dependencies and project configuration
├── generate_certs.sh        # Script to generate self-signed certificates
├── README.md                # This file
├── cert.pem                 # TLS certificate (generated)
└── key.pem                  # TLS private key (generated)
```

## Dependencies

- `tokio`: Async runtime (1.48.0)
- `axum`: Modern web framework (0.8.7)
- `axum-server`: Server utilities with TLS support (0.7.1)
- `bytes`: Byte manipulation (1.0)
- `serde`: Serialization/deserialization (1.0)
- `serde_json`: JSON support (1.0)
- `tracing`: Structured logging (0.1)
- `tracing-subscriber`: Log subscriber implementation (0.3)

## Migration Note

This project was successfully migrated from **Warp 0.3** to **Axum 0.8.7** for:

- **Better maintenance**: Axum is an official Tokio project with active development
- **Modern TLS support**: Native integration with rustls for secure HTTPS
- **Improved performance**: More efficient request handling
- **Future-proofing**: Continued support and feature development

## Performance Considerations

This server is designed for performance testing with the following characteristics:

- Non-blocking async I/O using Tokio
- Efficient request handling with Axum framework
- Minimal processing overhead
- Support for both HTTP and HTTPS connections
- Built-in request timing and logging

## Error Handling

- Returns `415 Unsupported Media Type` for non `text/plain` content types
- Graceful fallback to HTTP-only mode if TLS certificates are not available
- Comprehensive logging for debugging and monitoring
