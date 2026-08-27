#!/bin/sh

set -e

# https://github.com/nextest-rs/nextest/releases
readonly version="0.9.143"
readonly sha256sum="6d891c18105ec2d33f6e441a4f92b7ccab47ba263e22055c8bb66884243f3389"
readonly filename="x86_64-unknown-linux-musl.tar.gz"

cd .gitlab

echo "$sha256sum  $filename" > cargo-nextest.sha256sum
curl -OL "https://get.nexte.st/$version/$filename"
sha256sum --check cargo-nextest.sha256sum
tar -xf "$filename"
