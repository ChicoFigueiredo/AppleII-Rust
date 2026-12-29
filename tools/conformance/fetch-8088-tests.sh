#!/usr/bin/env bash
# Baixa o SingleStepTests/8088 v3 (licença MIT) num SHA fixo para o cache fora do Git (~850 MB).
set -euo pipefail

REPO_URL="https://github.com/SingleStepTests/8088"
PINNED_SHA="d9d99b76bad5457042fff1ac946c03901f2dc045"   # v3.1, 2026-12-24
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
CACHE_DIR="${I8088_TESTS_CACHE:-$ROOT/target/conformance-cache/cpu-cards/8088-tests}"

mkdir -p "$(dirname "$CACHE_DIR")"
if [ ! -d "$CACHE_DIR/.git" ]; then
    git clone --no-checkout --filter=blob:none "$REPO_URL" "$CACHE_DIR"
fi
if ! git -C "$CACHE_DIR" cat-file -e "${PINNED_SHA}^{commit}" 2>/dev/null; then
    git -C "$CACHE_DIR" fetch origin
fi
git -C "$CACHE_DIR" sparse-checkout set docs v3/full
git -C "$CACHE_DIR" checkout --force --detach "$PINNED_SHA"
actual="$(git -C "$CACHE_DIR" rev-parse HEAD)"
if [ "$actual" != "$PINNED_SHA" ]; then
    echo "ERRO: SHA obtido $actual difere do fixado $PINNED_SHA" >&2
    exit 1
fi
echo "SingleStepTests/8088 em $actual ($CACHE_DIR/v3/full)"
