#!/bin/sh

set -e

readonly version="0.43.0"
readonly sha256sum="572a0c2a870601c16f2e2533715851c2575c59957ff366d937e21d0b8fc8eb59"
readonly filename="cargo-semver-checks-x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-semver-checks.sha256sum
curl -OL "https://github.com/obi1kenobi/cargo-semver-checks/releases/download/v$version/$filename"
sha256sum --check cargo-semver-checks.sha256sum
tar -xf "$filename"
