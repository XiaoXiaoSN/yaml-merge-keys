#!/bin/sh

set -e

readonly version="0.44.0"
readonly sha256sum="7597bb67899fb18a110033df1c78f26e15fba0686f5863f08f13a664f353b4a0"
readonly filename="cargo-semver-checks-x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-semver-checks.sha256sum
curl -OL "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v$version/$filename"
sha256sum --check cargo-semver-checks.sha256sum
tar -xf "$filename"
