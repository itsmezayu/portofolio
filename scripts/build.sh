#!/usr/bin/env bash
set -euo pipefail
version=0.23.6
# The static build runs on Vercel without a dependency on the host glibc.
archive="zola-v$version-x86_64-unknown-linux-musl.tar.gz"
mkdir -p .tools
curl -fsSL --retry 3 "https://github.com/getzola/zola/releases/download/v$version/$archive" -o ".tools/$archive"
echo "7d77a4220a4f699cba2fc0e0c7859f780e887e269159ad4fab90e11ea16c906f  .tools/$archive" | sha256sum -c -
tar -xzf ".tools/$archive" -C .tools zola
export PATH="$PWD/.tools:$PATH"
base="${SITE_URL:-https://${VERCEL_URL:?Set SITE_URL or VERCEL_URL}}"
zola build --base-url "${base%/}"
