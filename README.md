# SANDSTONE — Küresel Ekonomi, Hazine ve Vergi Terminali (İlk 100 Ülke)

[![Canlı Terminal](https://img.shields.io/badge/Canl%C4%B1%20Terminal-GitHub%20Pages-9A7B56?style=for-the-badge)](https://sonnerg2-oss.github.io/sandstone-gdt/)
[![Rust + WASM](https://img.shields.io/badge/Core-Rust%20%2B%20WASM-4E6E58?style=for-the-badge&logo=rust&logoColor=white)](#rust-çalışma-alanı-mimarisi)
[![DuckDB-Wasm](https://img.shields.io/badge/SQL%20Studio-DuckDB--Wasm%20%2B%20Parquet-4A6572?style=for-the-badge)](https://sonnerg2-oss.github.io/sandstone-gdt/)
[![Lisans: MIT](https://img.shields.io/badge/Lisans-MIT-755B3E?style=for-the-badge)](#lisans)

**SANDSTONE**, dünyanın en büyük **100 ekonomisinin** 2019–2026 dönemine ait makroekonomik göstergelerini, hazine/borç/rezerv verilerini, kademeli vergi mevzuatlarını, asgari ücret ve yaşam maliyetlerini tek bir sunucusuz (serverless) finansal terminalde birleştiren açık kaynaklı veri platformudur.

Bloomberg/TradingView yoğunluğundaki analiz yeteneklerini, göz yormayan sıcak editoryal **Sandstone** (kumtaşı/fildişi, bronz, adaçayı ve kiremit) tasarım diliyle ve tamamen tarayıcı içinde çalışan **Rust WebAssembly + DuckDB-Wasm** motorlarıyla sunar.

🔗 **Canlı Uygulama:** [https://sonnerg2-oss.github.io/sandstone-gdt/](https://sonnerg2-oss.github.io/sandstone-gdt/)

---

## Öne Çıkan Özellikler

* **Bir Bakışta Ekonomi & Hazine Şeridi:** Seçili ülke için Nominal GSYİH, Yıllık Enflasyon, Reel Büyüme, İşsizlik, Aylık Taban Ücret (USD) ve 6'lı Hazine/Demografi şeridi (*Nüfus, Kişi Başı SAGP, Kamu Borcu, Bütçe Dengesi, Döviz & Altın Rezervleri, Cari Denge*).
* **7 Modlu Etkileşimli Zaman Serisi Grafiği (2019–2026):** En fazla 4 ülkeyi aynı grafikte *Enflasyon (%)*, *2019 = 100 Birikimli Endeks*, *Devlet Harcaması (%)*, *Nominal GSYİH*, *Kamu Borcu*, *Döviz Rezervi* ve *SAGP* modlarında kıyaslama; COFOG bütçe dağılımı ve grafik üzeri mevzuat olay (`◆`) işaretçileri.
* **3 Modlu Rust WASM Vergi & Alım Gücü Simülatörü:**
  * **Maaşlı Çalışan:** Kademeli gelir vergisi dilimleri, çalışan/işveren SGK tavanı, **OECD Toplam Vergi Takozu**, **2019 = 100 Reel Alım Gücü** (yerel + ABD TÜFE deflatörlü reel USD), Expat muafiyeti ve ortalama şehir kirası düşümü.
  * **Şirket + Kâr Payı:** Kurumlar vergisi + temettü stopajı bileşik efektif oranı.
  * **Kripto & Borsa Kazancı:** Gerçekleşen sermaye kazancı vergisi hesabı.
  * **100 Ülke Anlık Net Sıralaması:** Seçilen brüt USD gelir için tüm 100 ekonomiyi Rust WASM ile milisaniyeler içinde sıralar.
* **Kişiselleştirilebilir Bento Arayüzü & Tarayıcı Tablosu:** Sürükle-bırak panel yerleşimi (`⇄` sütun değişimi, `⤢` tam genişlik), satır sürükleme/oklarla sıralama, sürüklenebilir tablo sütunları, yıldızlı **`★ Listem`** takibi, `localStorage` kalıcılığı ve JSON **Yedekle / Yükle**.
* **Etkileşimli Dünya Haritası (Robinson TopoJSON):** Sıfır dış CDN bağımlılıklı, 12 farklı ısı haritası katmanı (*Enflasyon, Kurumlar V., KDV, Kripto V., $60k Net Maaş, GSYİH, SAGP, Kamu Borcu, Rezerv, Hukukun Üstünlüğü, Yolsuzluk CPI, Kripto Yasal Statüsü*), 8 tıklanabilir finans merkezi (*SGP, HKG, BHR, QAT, ARE, KWT, LUX, CYP*) ve 5 bölge hızlı odaklanması.
* **8 Tablolu DuckDB-Wasm SQL Stüdyosu:** Tarayıcı içinde doğrudan **ZSTD Apache Parquet** okuyabilen sunucusuz SQL editörü, 12 hazır analitik sorgu, CSV/JSON/Parquet dışa aktarım ve Python/Rust kod şablonları.

---

## 7 Katmanlı Veri Mimarisi

Platformun tüm veri kaynakları sürüm kontrollü ve doğrulanabilir 7 katman halinde yapılandırılmıştır:

| Katman | Dizin / Dosya | İçerik ve Format |
| :--- | :--- | :--- |
| **1. Panel Zaman Serisi** | `data/timeseries/macro_long_2019_2026.{csv,parquet}` | 100 ülke × 8 yıl (2019–2026) × 11 gösterge (~8.800 satır, ZSTD Parquet & CSV) |
| **2. Hiyerarşik Vergi Kuralları** | `data/rules/taxes/{ISO3}.json` | 100 ülke için 2026 gelir dilimleri, SGK oran/tavanları, KDV, kurumlar, kripto ve resmi kaynak URL'leri |
| **3. Mekânsal (Coğrafi)** | `data/spatial/world_110m.topo.json` | 174 ülke poligonu + 8 finans merkezi noktası içeren yerelleştirilmiş TopoJSON v1.0 |
| **4. İlişkisel Ağlar (Graph)** | `data/networks/{tax_treaties,bilateral_flows}.json` | Çifte Vergiyi Önleme (DTA) anlaşmaları, 36 ikili dış ticaret koridoru ve 29 göç/yetenek koridoru |
| **5. Olay & Mevzuat Akışı** | `data/events/policy_changes.jsonl` | 2020–2026 arası 26 doğrulanmış vergi, asgari ücret, kripto ve merkez bankası kararı |
| **6. Nitel & Yönetişim** | `data/qualitative/governance_2026.json` | 100 ülke için Hukukun Üstünlüğü (WGI), Yolsuzluk Algısı (CPI), kripto yasal statüsü ve dijital göçebe vizesi |
| **7. Terminal Önbelleği & FX** | `data/cache/terminal_cache.v1.json`, `data/fx/` | Tek istekte yüklenen birleştirilmiş terminal önbelleği ve canlı ECB + geniş FX kur tablosu |

---

## Rust Çalışma Alanı Mimarisi

Tüm veri şemaları, vergi hesaplamaları, ETL senkronizasyonu ve doğrulama kuralları 7 sandıklı (crate) bir Rust Workspace içinde tek kaynak (single source of truth) olarak yazılmıştır:

```text
World Bank v2 + IMF WEO + ECB (Frankfurter) + Open FX
                         │
                         ▼
                   [ gdt-etl ] ──► data/timeseries/*.csv & data/fx/*.json
                         │
            ┌────────────┴────────────┐
            ▼                         ▼
 [ scripts/export_parquet.py ]  [ gdt-cache-builder ] ──► terminal_cache.v1.json
            │                         │
            ▼                         ▼
    macro_long.parquet         [ gdt-validator ] (CI Bütünlük Denetimi)
            │                         │
            └────────────┬────────────┘
                         ▼
         GitHub Pages (web/index.html + gdt-wasm + DuckDB-Wasm)
```

| Crate | Rolü |
| :--- | :--- |
| `crates/gdt-schema` | 7 veri katmanının tamamı için ortak `serde` tipleri ve deterministik finansal veri yapıları |
| `crates/gdt-tax-engine` | `rust_decimal` tabanlı kuruş hassasiyetli gelir, kurumlar, SGK tavanı, vergi takozu, reel alım gücü ve sermaye kazancı motoru |
| `crates/gdt-wasm` | `gdt-tax-engine` çekirdeğini tarayıcıya açan `wasm-bindgen` paketi (`simulate_tax_json`, `simulate_corporate_json`, `simulate_capital_gains_json`, `compare_countries_json`) |
| `crates/gdt-etl` | World Bank v2 API, IMF DataMapper WEO tahminleri, Frankfurter (ECB) ve geniş FX senkronizasyon istemcisi |
| `crates/gdt-cache-builder` | 7 katmanı birleştirip `data/cache/terminal_cache.v1.json` dosyasını ve canlı `as_of_date` damgasını üretir |
| `crates/gdt-validator` | 100/100 ülke kapsaması, şema uyumu ve veri tutarlılığı doğrulayıcısı |
| `crates/gdt-mcp` | Yapay zekâ ajanları için Model Context Protocol (MCP) sunucu altyapısı |

---

## Otomatik Veri Senkronizasyonu ve Yayın Zinciri

Depoda 3 GitHub Actions iş akışı birbirine bağlı çalışır:

1. **CI (`ci.yml`):** Her push ve PR'da Rust testlerini (`cargo test --workspace`), önbellek derlemesini ve `gdt-validator` bütünlük kontrolünü çalıştırır.
2. **Scheduled ETL (`sync-data.yml`):** Her Pazartesi (veya manuel `Run workflow` ile) 100 ülke × 11 göstergeyi World Bank + IMF WEO'dan, güncel kurları ECB + Open FX'ten çeker; `.parquet` ve `terminal_cache.v1.json` dosyalarını üretip `main` dalına işler.
3. **Deploy (`deploy-pages.yml`):** Hem `main` dalına yapılan push'larda hem de `Scheduled ETL` başarıyla tamamlandığında (`workflow_run`) `gdt-wasm` paketini derler, Parquet çıktısını günceller ve **GitHub Pages** yayınına çıkarır.

---

## Yerel Kurulum ve Geliştirme

### Gereksinimler
* [Rust](https://rustup.rs/) (`stable`) ve `wasm-pack`
* Python 3.10+ (`duckdb` paketi — yalnızca `.parquet` üretimi için)

### Adımlar

```bash
# 1. Depoyu klonlayın
git clone https://github.com/sonnerg2-oss/sandstone-gdt.git
cd sandstone-gdt

# 2. Rust testlerini ve veri doğrulayıcıyı çalıştırın
cargo test --workspace
cargo run --release --bin gdt-cache-builder
cargo run --release --bin gdt-validator

# 3. (İsteğe bağlı) Canlı World Bank + IMF + ECB verilerini çekin ve Parquet üretin
cargo run --release --bin gdt-etl
python scripts/export_parquet.py

# 4. WASM vergi motorunu derleyin
wasm-pack build crates/gdt-wasm --target web --out-dir ../../web/pkg

# 5. Yerel HTTP sunucusuyla terminali açın
python -m http.server 8080
# Tarayıcıda: http://localhost:8080/web/
```

---

## Veri Kaynakları ve Sorumluluk Reddi

* **Makro & Hazine:** World Bank Open Data API v2, IMF World Economic Outlook (DataMapper WEO)
* **Döviz Kurları:** Avrupa Merkez Bankası (Frankfurter API) & Open Exchange Rates API
* **Mekânsal Sınırlar:** Natural Earth 110m (TopoJSON)
* **Vergi & Yönetişim:** Ülkelerin resmi maliye/gelir idaresi mevzuatları, World Governance Indicators (WGI) ve Transparency International (CPI) referansları

> *Bu platform bilgilendirme, araştırma ve karşılaştırmalı makroekonomik analiz amaçlıdır; hukuki veya mali müşavirlik tavsiyesi yerine geçmez.*

---

## Lisans

Bu proje [MIT Lisansı](LICENSE) altında açık kaynaklı olarak sunulmaktadır. Katkılar, yeni vergi kuralları ve mevzuat güncellemeleri için Pull Request gönderebilirsiniz.