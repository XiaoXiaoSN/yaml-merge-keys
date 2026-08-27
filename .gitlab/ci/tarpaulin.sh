#!/bin/sh

set -e

# https://github.com/xd009642/tarpaulin/releases
readonly version="0.37.2"

case "$( uname -s )-$(uname -m)" in
    Linux-aarch64)
        sha256sum="f94bfd24784134d03b61872d0f52f192325a9a2b0511d09fab37acb84e65a603"
        platform="aarch64-unknown-linux-musl"
        ;;
    Linux-x86_64)
        sha256sum="837dc54d21da101e96e888c6f6680d25f3c06554b0614880ea385cdf68cd5173"
        platform="x86_64-unknown-linux-musl"
        ;;
    *)
        echo "Unrecognized platform $( uname -s )-$( uname -m )"
        exit 1
        ;;
esac
readonly sha256sum
readonly platform

readonly filename="cargo-tarpaulin-$platform"
readonly tarball="$filename.tar.gz"

cd .gitlab

echo "$sha256sum  $tarball" > tarpaulin.sha256sum
curl -OL "https://github.com/xd009642/tarpaulin/releases/download/$version/$tarball"
sha256sum --check tarpaulin.sha256sum
tar xf "$tarball"
