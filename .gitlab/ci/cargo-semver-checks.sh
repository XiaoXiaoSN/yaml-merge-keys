#!/bin/sh

set -e

readonly version="0.46.0"
readonly sha256sum="5114ac97744a3eede2b68f041da5ded2c494933483282a366810a334629c6264"
readonly filename="cargo-semver-checks-x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-semver-checks.sha256sum
curl -OL "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v$version/$filename"
sha256sum --check cargo-semver-checks.sha256sum
tar -xf "$filename"
