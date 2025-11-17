#!/bin/bash
# Generate self-signed certificate for HTTPS testing
echo "Generating self-signed certificate for localhost..."

# Create private key
openssl genrsa -out key.pem 2048

# Create certificate signing request
openssl req -new -key key.pem -out cert.csr -subj "/C=US/ST=State/L=City/O=Test/OU=Test/CN=localhost"

# Create self-signed certificate
openssl x509 -req -in cert.csr -signkey key.pem -out cert.pem -days 365

# Clean up CSR
rm cert.csr

echo "Certificates generated successfully:"
echo "- Private key: key.pem"
echo "- Certificate: cert.pem"
echo ""
echo "Use these files for HTTPS server configuration."