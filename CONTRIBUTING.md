# Katkıda Bulunma Rehberi

Sandstone — Dünya Ekonomi ve Vergi Rehberi, **100 ülke** için açık kaynak Rust + WebAssembly tabanlı veri platformudur.

## Veri Güncelleme Adımları
1. `data/rules/taxes/{ISO3}.json` dosyasını güncelleyin (dosya adı ISO3 ile birebir eşleşmelidir).
2. Tüm oranları ve dilimleri string (`"20.00"`) olarak girin; son dilimin `up_to_local` değeri `null` olmalıdır.
3. Resmi devlet kaynağı (`https://`) ekleyin.
4. Yerel kalite kapısını çalıştırın:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo run --bin gdt-validator
   cargo run --bin gdt-cache-builder
   ```
