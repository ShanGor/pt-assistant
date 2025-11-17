#!/bin/bash
# Generate self-signed certificate for HTTPS testing
echo "Generating self-signed certificate for localhost..."

# Create private key (ECDSA with modern curve)
openssl ecparam -name secp384r1 -genkey -noout -out key.pem

# Create certificate signing request
openssl req -new -key key.pem -out cert.csr -subj "/C=US/ST=State/L=City/O=Test/OU=Test/CN=localhost"

# Create self-signed certificate with SHA256 and modern version
openssl x509 -req -in cert.csr -signkey key.pem -out cert.pem -days 365 -sha256

# Clean up CSR
rm cert.csr

echo "Certificates generated successfully:"
echo "- Private key: key.pem (ECDSA secp384r1)"
echo "- Certificate: cert.pem (SHA256, modern version)"
echo ""
echo "Use these files for HTTPS server configuration."