#!/bin/sh

set -e

readonly version="0.9.108"
readonly sha256sum="e95302e5f99544789b3420227de4d21ca7dec962d4b8073af10c851b4802a73e"
readonly filename="x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-nextest.sha256sum
curl -OL "https://get.nexte.st/$version/$filename"
sha256sum --check cargo-nextest.sha256sum
tar -xf "$filename"
