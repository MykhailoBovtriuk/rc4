#!/bin/sh
# Ad-hoc signatures change with every build, and macOS ties Accessibility to the exact signature,
# so each rebuild silently loses the permission. A designated requirement on the bundle id alone
# keeps the grant across local rebuilds. Releases get a real self-signed identity (plan 9).
set -eu
app="${1:-../../target/release/bundle/macos/rc4.app}"
codesign --force --deep --sign - \
  --requirements '=designated => identifier "io.github.mykhailobovtriuk.rc4"' "$app"
codesign -d -r- "$app" 2>&1 | grep designated
