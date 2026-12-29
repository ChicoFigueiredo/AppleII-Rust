#!/usr/bin/env bash
# Baixa os vetores de instrução única do MC6809 (neetandev/m6809, dados MIT-0, gerados com o
# núcleo do MAME) num SHA fixo para o cache fora do Git.
set -euo pipefail

REPO_URL="https://github.com/neetandev/m6809"
PINNED_SHA="9dd7b59284ecc2667268149dbad049e91e36cc9e"   # master em 2026-12-28
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CACHE_DIR="${M6809_TESTS_CACHE:-$ROOT/target/conformance-cache/cpu-cards/6809-tests}"

mkdir -p "$CACHE_DIR"
[ -d "$CACHE_DIR/repo" ] || git clone --no-checkout --filter=blob:none "$REPO_URL" "$CACHE_DIR/repo"
git -C "$CACHE_DIR/repo" sparse-checkout set v1
git -C "$CACHE_DIR/repo" checkout --force --detach "$PINNED_SHA"
actual="$(git -C "$CACHE_DIR/repo" rev-parse HEAD)"
if [ "$actual" != "$PINNED_SHA" ]; then
    echo "ERRO: SHA obtido $actual difere do fixado $PINNED_SHA" >&2
    exit 1
fi

mkdir -p "$CACHE_DIR/v1"
cp "$CACHE_DIR"/repo/v1/{manifest.txt,metadata.json,LICENSE} "$CACHE_DIR/v1/"
for f in "$CACHE_DIR"/repo/v1/*.moo.gz; do
    name="$(basename "$f" .gz)"
    gzip -dc "$f" > "$CACHE_DIR/v1/$name"
done
echo "neetandev/m6809 em $actual ($CACHE_DIR/v1)"
