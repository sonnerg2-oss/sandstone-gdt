#!/usr/bin/env bash
set -euo pipefail

REPO_URL="${1:-}"
if [ -z "$REPO_URL" ]; then
  echo "Kullanım: ./scripts/deploy.sh https://github.com/<KULLANICI_ADINIZ>/<REPO_ADI>.git"
  exit 1
fi

echo "[1/4] Opsiyonel yerel Rust format & test kontrolü..."
if command -v cargo >/dev/null 2>&1; then
  cargo fmt --all
  cargo test --workspace
  cargo run --bin gdt-validator
else
  echo "      (Yerel Rust bulunamadı — derleme ve WASM build GitHub Actions üzerinde çalışacak.)"
fi

echo "[2/4] Git deposu hazırlanıyor..."
if [ ! -d ".git" ]; then
  git init
fi
git add .
git diff --staged --quiet || git commit -m "feat: launch Sandstone Top-100 Rust/WASM live terminal"
git branch -M main

echo "[3/4] Uzak repo bağlanıyor: $REPO_URL"
if git remote get-url origin >/dev/null 2>&1; then
  git remote set-url origin "$REPO_URL"
else
  git remote add origin "$REPO_URL"
fi

echo "[4/4] GitHub'a gönderiliyor..."
git push -u origin main

echo ""
echo "TAMAMLANDI! Son 2 adım (GitHub web arayüzünden):"
echo "  1. Settings -> Pages -> Build and deployment -> Source: 'GitHub Actions' seçin."
echo "  2. Actions sekmesinden 'Deploy Sandstone Terminal' ve 'Scheduled ETL' iş akışlarını izleyin."
