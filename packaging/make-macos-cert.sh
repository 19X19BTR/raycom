#!/bin/bash
# 生成 Raycom 的自签名代码签名证书（一次性）。证书只在登录钥匙串里，私钥不外传。
set -euo pipefail
D="${1:-/tmp/raycom-sign}"
mkdir -p "$D"; cd "$D"
cat > cert.cnf <<'CNF'
[req]
distinguished_name=dn
x509_extensions=ext
prompt=no
[dn]
CN=Raycom Development
O=Raycom
C=CN
[ext]
basicConstraints=critical,CA:false
keyUsage=critical,digitalSignature
extendedKeyUsage=critical,codeSigning
CNF
openssl req -x509 -newkey rsa:2048 -sha256 -days 3650 -nodes -keyout raycom.key -out raycom.crt -config cert.cnf
openssl pkcs12 -export -out raycom.p12 -inkey raycom.key -in raycom.crt -passout pass:raycom -name "Raycom Development"
security import raycom.p12 -k ~/Library/Keychains/login.keychain-db -P raycom -T /usr/bin/codesign -A
security add-trusted-cert -d -r trustRoot -p codeSign -k ~/Library/Keychains/login.keychain-db raycom.crt
security find-identity -v -p codesigning | grep -i raycom
