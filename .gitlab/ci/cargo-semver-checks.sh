#!/bin/sh

set -e

# https://github.com/obi1kenobi/cargo-semver-checks/releases
readonly version="0.50.0"
readonly sha256sum="5763f6f62310f76428ba19d42cac060c56e07a1b8e3be0394c8c686398978f48"
readonly filename="cargo-semver-checks-x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-semver-checks.sha256sum
curl -OL "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v$version/$filename"
sha256sum --check cargo-semver-checks.sha256sum
tar -xf "$filename"
