# Sandstone — Dünya Ekonomi ve Vergi Rehberi (İlk 100 Ülke · v5 DuckDB-Wasm + Canlı Veri)

[![CI — 100-Country & Rust Gate](https://img.shields.io/badge/CI-Rust%20%2B%20WASM%20%2B%20DuckDB-9A7B56)](#)
[![Coverage](https://img.shields.io/badge/Coverage-100%2F100%20Countries-4E6E58)](#)
[![Live APIs](https://img.shields.io/badge/Live-World%20Bank%20%2B%20IMF%20%2B%20ECB-4A6572)](#)
[![License: MIT](https://img.shields.io/badge/License-MIT-E7DCCB)](#)

Göz yormayan **Sandstone** arayüzü, günlük konuşma dilindeki metinleri, tarayıcı içi **DuckDB-Wasm SQL Stüdyosu**, **canlı World Bank + IMF WEO + ECB (Frankfurter)** veri besleme hattı ve **7 sandıklı Rust + WebAssembly + MCP** mimarisiyle dünyanın en büyük **100 ülkesini (2019–2026)** kapsayan açık kaynak platform.

## 1. Tek Komutla Canlı World Bank + IMF + ECB Verisiyle Besleme

**Rust ile (Önerilen):**
```bash
cargo run --release --bin gdt-etl -- --date-range 2019:2026
cargo run --release --bin gdt-cache-builder
cargo run --release --bin gdt-validator
```

**Veya sıfır bağımlılıklı Python betiğiyle (Rust kurulu olmasa bile):**
```bash
python3 scripts/sync_live_data.py
```

*(GitHub üzerinde **Actions → Scheduled ETL → Run workflow** butonuna tıklayarak da depoyu tarayıcıdan canlı verilerle güncelleyebilirsiniz.)*

## 2. Tarayıcıda Sandstone Terminali & DuckDB-Wasm SQL Stüdyosu

```bash
wasm-pack build crates/gdt-wasm --release --target web --out-dir ../../web/pkg
python3 -m http.server 8080
# -> http://localhost:8080/web/
```

Arayüz açıldığında:
- Üst çubuktaki **↻ Canlı ECB Kuru** ve **↻ Dünya Bankası Canlı** düğmeleriyle tarayıcıdan doğrudan canlı kur ve makro veri çekebilirsiniz.
- **Veri Sorgula (DuckDB-Wasm SQL)** sekmesinde `countries`, `taxes`, `macro` (4.000 satır) ve `treaties` tablolarına tam SQL yazabilir, sonuçları CSV/JSON indirebilirsiniz.
