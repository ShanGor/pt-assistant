#!/bin/bash
# Generate self-signed certificate for HTTPS testing
echo "Generating self-signed certificate for localhost..."

# Create private key (ECDSA with modern curve)
openssl ecparam -name secp384r1 -genkey -noout -out key.pem

# Create certificate signing request
openssl req -new -key key.pem -out cert.csr -subj "/C=US/ST=State/L=City/O=Test/OU=Test/CN=localhost"

# Create a proper v3 certificate with extensions
cat > v3.ext << EOF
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
openssl x509 -req -in cert.csr -signkey key.pem -out cert.pem -days 365 -sha256 -extensions v3_req -extfile v3.ext

# Clean up CSR and extensions file
rm cert.csr v3.ext

echo "Certificates generated successfully:"
echo "- Private key: key.pem (ECDSA secp384r1)"
echo "- Certificate: cert.pem (Version 3 with proper extensions, SHA256)"
echo ""
echo "Certificate includes Subject Alternative Names for:"
echo "  - localhost"
echo "  - *.localhost"
echo "  - 127.0.0.1"
echo "  - ::1"
echo ""
echo "Use these files for HTTPS server configuration."