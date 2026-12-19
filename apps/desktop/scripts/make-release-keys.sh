#!/bin/sh
# Usage: sh apps/desktop/scripts/make-release-keys.sh <new folder outside the repository>
# Run once. Makes the update key and the self-signed macOS certificate that every release uses,
# and writes the public key into tauri.conf.json. Whoever loses the folder cannot update
# installed copies any more; whoever leaks it lets others sign updates.
set -eu
out="${1:?give a new folder for the keys}"
desktop="$(cd "$(dirname "$0")/.." && pwd)"
umask 077
mkdir "$out"
out="$(cd "$out" && pwd)"

/usr/bin/openssl rand -hex 24 | tr -d '\n' > "$out/TAURI_SIGNING_PRIVATE_KEY_PASSWORD"
/usr/bin/openssl rand -hex 24 | tr -d '\n' > "$out/MACOS_CERTIFICATE_PASSWORD"

(cd "$desktop" && pnpm exec tauri signer generate --ci \
  -p "$(cat "$out/TAURI_SIGNING_PRIVATE_KEY_PASSWORD")" -w "$out/TAURI_SIGNING_PRIVATE_KEY" > /dev/null)

cat > "$out/certificate.conf" <<'CONF'
[req]
distinguished_name = name
x509_extensions = signing
prompt = no
[name]
CN = rc4 release
[signing]
basicConstraints = critical, CA:false
keyUsage = critical, digitalSignature
extendedKeyUsage = critical, codeSigning
CONF
/usr/bin/openssl req -x509 -newkey rsa:2048 -nodes -days 7300 -config "$out/certificate.conf" \
  -keyout "$out/key.pem" -out "$out/certificate.pem" 2> /dev/null
/usr/bin/openssl pkcs12 -export -name "rc4 release" -inkey "$out/key.pem" -in "$out/certificate.pem" \
  -passout "file:$out/MACOS_CERTIFICATE_PASSWORD" -out "$out/certificate.p12"
/usr/bin/openssl base64 -A -in "$out/certificate.p12" -out "$out/MACOS_CERTIFICATE"
rm "$out/key.pem" "$out/certificate.conf" "$out/certificate.p12"

node -e '
  const fs = require("node:fs");
  const [conf, key] = process.argv.slice(1);
  const text = fs.readFileSync(conf, "utf8");
  const next = text.replace(/"pubkey": "[^"]*"/, () => `"pubkey": "${fs.readFileSync(key, "utf8").trim()}"`);
  if (next === text) throw new Error("no pubkey line in tauri.conf.json");
  fs.writeFileSync(conf, next);
' "$desktop/src-tauri/tauri.conf.json" "$out/TAURI_SIGNING_PRIVATE_KEY.pub"

echo "Done. Add four repository secrets on GitHub; each file in $out is named after its secret."
echo "Then keep the folder in a password manager. Commit only tauri.conf.json."
