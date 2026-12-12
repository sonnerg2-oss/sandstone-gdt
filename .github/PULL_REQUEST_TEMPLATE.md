## Değişiklik Özeti
- [ ] Ülke vergi profili güncellemesi (`data/rules/taxes/{ISO3}.json`)
- [ ] Kur / zaman serisi / mevzuat olayı güncellemesi
- [ ] Rust çekirdeği (`crates/`) veya Sandstone arayüzü (`web/`) iyileştirmesi

## Doğrulama Kontrol Listesi
- [ ] `source_url` resmi devlet `https://` kaynağına işaret ediyor
- [ ] `cargo fmt --all -- --check` ve `cargo clippy --workspace --all-targets -- -D warnings` geçti
- [ ] `cargo test --workspace` geçti (100 ülke × 3 gelir seviyesi regresyonu)
- [ ] `cargo run --bin gdt-validator` 7/7 `[OK]` verdi
