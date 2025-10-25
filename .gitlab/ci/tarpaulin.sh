#!/bin/sh

set -e

readonly version="0.34.1"
readonly sha256sum="53ce7406f85600d9e5fca539f0b424bc00ff99b7bd5de94a9a5afcc4fe0bddd9"
readonly filename="cargo-tarpaulin-x86_64-unknown-linux-musl"
readonly tarball="$filename.tar.gz"

cd .gitlab

echo "$sha256sum  $tarball" > tarpaulin.sha256sum
curl -OL "https://github.com/xd009642/tarpaulin/releases/download/$version/$tarball"
sha256sum --check tarpaulin.sha256sum
tar xf "$tarball"
