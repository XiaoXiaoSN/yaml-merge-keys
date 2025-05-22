#!/bin/sh

set -e

readonly version="0.32.7"
readonly sha256sum="67a61b2b271488e2d0cb718ccec384d0f296703f3c810f80ea5d46484c5d463b"
readonly filename="cargo-tarpaulin-x86_64-unknown-linux-musl"
readonly tarball="$filename.tar.gz"

cd .gitlab

echo "$sha256sum  $tarball" > tarpaulin.sha256sum
curl -OL "https://github.com/xd009642/tarpaulin/releases/download/$version/$tarball"
sha256sum --check tarpaulin.sha256sum
tar xf "$tarball"
