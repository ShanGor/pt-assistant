#!/bin/bash
# Generate RSA certificates for the certs directory
echo "Generating RSA certificates for certs/custom.pem and certs/custom-key.pem..."

# Create private key (RSA 2048)
openssl genrsa -out certs/custom-key.pem 2048

# Create certificate signing request
openssl req -new -key certs/custom-key.pem -out certs/custom.csr -subj "/C=US/ST=State/L=City/O=Test/OU=Test/CN=localhost"

# Create a proper v3 certificate with extensions
cat > certs/custom_v3.ext << EOF
[v3_req]
authorityKeyIdentifier=keyid,issuer
basicConstraints=CA:FALSE
keyUsage = digitalSignature, nonRepudiation, keyEncipherment, dataEncipherment
subjectAltName = @alt_names

[alt_names]
DNS.1 = localhost
DNS.2 = *.localhost
IP.1 = 127.0.0.1
IP.2 = ::1
EOF

# Create self-signed Version 3 certificate with SHA256 and proper extensions
openssl x509 -req -in certs/custom.csr -signkey certs/custom-key.pem -out certs/custom.pem -days 365 -sha256 -extensions v3_req -extfile certs/custom_v3.ext

# Clean up CSR and extensions file
rm certs/custom.csr certs/custom_v3.ext

echo "Custom certificates generated successfully:"
echo "- Private key: certs/custom-key.pem (RSA 2048)"
echo "- Certificate: certs/custom.pem (Version 3 with proper extensions, SHA256)"
echo ""
echo "Certificate includes Subject Alternative Names for:"
echo "  - localhost"
echo "  - *.localhost"
echo "  - 127.0.0.1"
echo "  - ::1"
echo ""
echo "Use these files for alternate HTTPS server configuration."