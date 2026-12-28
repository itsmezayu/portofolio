#!/usr/bin/env bash
set -euo pipefail
version=0.23.6
archive="zola-v$version-x86_64-unknown-linux-gnu.tar.gz"
mkdir -p .tools
curl -fsSL --retry 3 "https://github.com/getzola/zola/releases/download/v$version/$archive" -o ".tools/$archive"
echo "8f5132b3522412d04e395e0b25f6d68613ad272a873e54a2b3ebf664873024a4  .tools/$archive" | sha256sum -c -
tar -xzf ".tools/$archive" -C .tools zola
export PATH="$PWD/.tools:$PATH"
base="${SITE_URL:-https://${VERCEL_URL:?Set SITE_URL or VERCEL_URL}}"
zola build --base-url "${base%/}"
