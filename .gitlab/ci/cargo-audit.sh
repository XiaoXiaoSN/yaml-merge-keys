#!/bin/sh

set -e

# https://github.com/rustsec/rustsec/releases
readonly version="0.22.2"
readonly sha256sum="7fb9497f8594b389e5fce5ef9b92db08432996895b2e0c5a0167a69ed445c428"
readonly basename="cargo-audit-x86_64-unknown-linux-musl-v$version"
readonly filename="$basename.tgz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-audit.sha256sum
curl -OL "https://github.com/rustsec/rustsec/releases/download/cargo-audit%2Fv$version/$filename"
sha256sum --check cargo-audit.sha256sum
tar --strip-components=1 -xf "$filename" "$basename/cargo-audit"
chmod +x cargo-audit
