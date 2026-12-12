use anyhow::{Context, Result};
use clap::Parser;
use gdt_schema::{DataStatus, Frequency, FxRateTable, IndicatorCatalog, Top100Manifest};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(
    name = "gdt-etl",
    about = "Live World Bank + IMF WEO fallback + Open ER & ECB FX ETL for Top 100 countries"
)]
struct Args {
    #[arg(long, default_value = "catalog/top100_manifest.json")]
    manifest: PathBuf,
    #[arg(long, default_value = "catalog/indicators.json")]
    indicators: PathBuf,
    #[arg(long, default_value = "2019:2026")]
    date_range: String,
    #[arg(long, default_value = "data/timeseries/macro_long_2019_2026.csv")]
    output_csv: PathBuf,
    #[arg(long, default_value = "data/fx/fx_rates_2026.json")]
    fx_path: PathBuf,
}

async fn fetch_json_with_retry(client: &reqwest::Client, url: &str) -> Result<serde_json::Value> {
    let mut delay = Duration::from_millis(450);
    for attempt in 1..=3 {
        match client.get(url).send().await {
            Ok(resp) if resp.status().is_success() => {
                return Ok(resp.json::<serde_json::Value>().await?);
            }
            Ok(resp) if attempt < 3 => {
                eprintln!(
                    "[gdt-etl] HTTP {} attempt {attempt} for {url}, retrying...",
                    resp.status()
                );
            }
            Err(err) if attempt < 3 => {
                eprintln!("[gdt-etl] Network error attempt {attempt}: {err}, retrying...");
            }
            Ok(resp) => anyhow::bail!("HTTP {} for {}", resp.status(), url),
            Err(err) => return Err(err.into()),
        }
        tokio::time::sleep(delay).await;
        delay *= 2;
    }
    unreachable!()
}

/// Syncs emerging-market FX rates first (open.er-api.com), then overwrites major currencies
/// with official ECB reference rates (Frankfurter) and official ECB as_of_date.
async fn sync_live_fx(client: &reqwest::Client, fx_path: &Path) -> Result<()> {
    let mut table: FxRateTable = serde_json::from_str(&fs::read_to_string(fx_path)?)?;
    let mut updated_broad = 0usize;
    let mut updated_ecb = 0usize;

    if let Ok(resp) = fetch_json_with_retry(client, "https://open.er-api.com/v6/latest/USD").await {
        if let Some(rates) = resp.get("rates").and_then(|v| v.as_object()) {
            for (cur, val) in rates {
                if !table.rates_local_per_usd.contains_key(cur) {
                    continue;
                }
                if let Some(num) = val.as_f64().filter(|&n| n > 0.0) {
                    if let Ok(dec_val) = Decimal::from_str(&format!("{num:.4}")) {
                        table.rates_local_per_usd.insert(cur.clone(), dec_val);
                        updated_broad += 1;
                    }
                }
            }
        }
    } else {
        eprintln!("[gdt-etl] Broad FX fallback skipped (keeping existing emerging rates)");
    }

    match fetch_json_with_retry(client, "https://api.frankfurter.app/latest?from=USD").await {
        Ok(resp) => {
            if let Some(date_str) = resp.get("date").and_then(|v| v.as_str()) {
                if let Ok(parsed_date) = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
                    table.as_of_date = parsed_date;
                }
            }
            if let Some(rates) = resp.get("rates").and_then(|v| v.as_object()) {
                for (cur, val) in rates {
                    if let Some(num) = val.as_f64().filter(|&n| n > 0.0) {
                        if let Ok(dec_val) = Decimal::from_str(&format!("{num:.4}")) {
                            table.rates_local_per_usd.insert(cur.clone(), dec_val);
                            updated_ecb += 1;
                        }
                    }
                }
            }
        }
        Err(err) => eprintln!("[gdt-etl] ECB FX skipped (keeping existing table): {err}"),
    }

    if updated_broad > 0 || updated_ecb > 0 {
        fs::write(fx_path, serde_json::to_string_pretty(&table)?)?;
        println!(
            "[gdt-etl] Synced FX ({updated_broad} broad + {updated_ecb} ECB official, as_of: {}) into {:?}",
            table.as_of_date, fx_path
        );
    }
    Ok(())
}

/// Fetches IMF DataMapper WEO series for 2019-2026 to fill World Bank data-lag gaps (2025-2026).
async fn fetch_imf_fallback(
    client: &reqwest::Client,
    imf_code: &str,
    scale_mult: f64,
) -> BTreeMap<(String, u16), f64> {
    let mut map = BTreeMap::new();
    if imf_code.is_empty() {
        return map;
    }
    let url = format!("https://www.imf.org/external/datamapper/api/v1/{imf_code}");
    let Ok(resp) = fetch_json_with_retry(client, &url).await else {
        eprintln!("[gdt-etl] IMF fallback unavailable for {imf_code}");
        return map;
    };
    if let Some(countries_obj) = resp
        .get("values")
        .and_then(|v| v.get(imf_code))
        .and_then(|v| v.as_object())
    {
        for (iso, years_val) in countries_obj {
            if iso.len() != 3 {
                continue;
            }
            if let Some(years_obj) = years_val.as_object() {
                for (yr_str, val) in years_obj {
                    if let (Ok(yr), Some(num)) = (yr_str.parse::<u16>(), val.as_f64()) {
                        if (2019..=2026).contains(&yr) {
                            map.insert((iso.clone(), yr), num * scale_mult);
                        }
                    }
                }
            }
        }
    }
    println!(
        "[gdt-etl] Loaded {} IMF WEO fallback points for {imf_code}",
        map.len()
    );
    map
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let manifest: Top100Manifest = serde_json::from_str(
        &fs::read_to_string(&args.manifest).with_context(|| format!("Read {:?}", args.manifest))?,
    )?;
    let catalog: IndicatorCatalog = serde_json::from_str(
        &fs::read_to_string(&args.indicators)
            .with_context(|| format!("Read {:?}", args.indicators))?,
    )?;

    let iso3_list: Vec<String> = manifest
        .countries
        .iter()
        .map(|c| c.iso3.as_str().to_string())
        .collect();
    let client = reqwest::Client::builder()
        .user_agent("Sandstone-GDT-ETL/0.5")
        .timeout(Duration::from_secs(30))
        .build()?;

    sync_live_fx(&client, &args.fx_path).await?;

    let mut existing: BTreeMap<(String, u16, String), (String, String, String)> = BTreeMap::new();
    if args.output_csv.exists() {
        let mut rdr = csv::Reader::from_path(&args.output_csv)?;
        for rec in rdr.records().flatten() {
            if let (Some(iso), Some(per), Some(ind), Some(val), Some(st), Some(src)) = (
                rec.get(0),
                rec.get(1),
                rec.get(3),
                rec.get(4),
                rec.get(6),
                rec.get(7),
            ) {
                if let Ok(yr) = per.parse::<u16>() {
                    existing.insert(
                        (iso.to_string(), yr, ind.to_string()),
                        (val.to_string(), st.to_string(), src.to_string()),
                    );
                }
            }
        }
    }

    if let Some(parent) = args.output_csv.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut wtr = csv::Writer::from_path(&args.output_csv)?;
    wtr.write_record([
        "country_iso3",
        "period",
        "frequency",
        "indicator_id",
        "value",
        "unit",
        "data_status",
        "source",
    ])?;

    let mut total_rows = 0usize;
    let mut wb_hits = 0usize;
    let mut imf_hits = 0usize;

    for ind in &catalog.indicators {
        if ind.primary_source.provider != "World Bank" {
            continue;
        }
        let wb_code = &ind.primary_source.code;
        let mut wb_map: BTreeMap<(String, u16), f64> = BTreeMap::new();

        for chunk in iso3_list.chunks(40) {
            let joined = chunk.join(";");
            let mut page = 1u64;
            loop {
                let url = format!(
                    "https://api.worldbank.org/v2/country/{joined}/indicator/{wb_code}?date={}&format=json&per_page=1000&page={page}",
                    args.date_range
                );
                let resp = match fetch_json_with_retry(&client, &url).await {
                    Ok(v) => v,
                    Err(err) => {
                        eprintln!(
                            "[gdt-etl] World Bank chunk skipped for {wb_code} page {page}: {err}"
                        );
                        break;
                    }
                };
                let total_pages = resp
                    .as_array()
                    .and_then(|a| a.first())
                    .and_then(|m| m.get("pages"))
                    .and_then(|p| p.as_u64())
                    .unwrap_or(1);
                if let Some(arr) = resp.get(1).and_then(|v| v.as_array()) {
                    for item in arr {
                        let iso = item
                            .get("countryiso3code")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let yr_opt = item
                            .get("date")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse::<u16>().ok());
                        let val_opt = item.get("value").and_then(|v| v.as_f64());
                        if iso.len() == 3 {
                            if let (Some(yr), Some(val)) = (yr_opt, val_opt) {
                                wb_map.insert((iso.to_string(), yr), val);
                            }
                        }
                    }
                }
                if page >= total_pages {
                    break;
                }
                page += 1;
            }
        }

        let imf_map = if ind.fallback_source.provider == "IMF_WEO" {
            let scale = match ind.indicator_id.as_str() {
                "macro.gdp_nominal_usd" => 1e9,
                "demographics.population_total" => 1e6,
                _ => 1.0,
            };
            fetch_imf_fallback(&client, &ind.fallback_source.code, scale).await
        } else {
            BTreeMap::new()
        };

        let freq_str = match ind.frequency {
            Frequency::Annual => "annual",
            Frequency::Quarterly => "quarterly",
            Frequency::Monthly => "monthly",
            Frequency::Daily => "daily",
        };

        for iso in &iso3_list {
            for yr in 2019u16..=2026u16 {
                let key = (iso.clone(), yr);
                let (val_str, status, source) = if let Some(v) = wb_map.get(&key) {
                    wb_hits += 1;
                    let st = if yr <= 2024 {
                        DataStatus::Actual
                    } else {
                        DataStatus::Preliminary
                    };
                    (format!("{v:.2}"), st, "World Bank")
                } else if let Some(v) = imf_map.get(&key) {
                    imf_hits += 1;
                    let st = if yr <= 2024 {
                        DataStatus::Actual
                    } else if yr == 2025 {
                        DataStatus::Preliminary
                    } else {
                        DataStatus::Forecast
                    };
                    (format!("{v:.2}"), st, "IMF WEO")
                } else if let Some((old_v, old_st, old_src)) =
                    existing.get(&(iso.clone(), yr, ind.indicator_id.clone()))
                {
                    let st = match old_st.as_str() {
                        "actual" => DataStatus::Actual,
                        "preliminary" => DataStatus::Preliminary,
                        "forecast" => DataStatus::Forecast,
                        _ => DataStatus::Estimated,
                    };
                    let src = if old_src == "World Bank" {
                        "World Bank"
                    } else {
                        "IMF WEO"
                    };
                    (old_v.clone(), st, src)
                } else {
                    (String::new(), DataStatus::Estimated, "World Bank")
                };

                let status_str = match status {
                    DataStatus::Actual => "actual",
                    DataStatus::Preliminary => "preliminary",
                    DataStatus::Forecast => "forecast",
                    DataStatus::Estimated => "estimated",
                };

                wtr.write_record([
                    iso.as_str(),
                    &yr.to_string(),
                    freq_str,
                    &ind.indicator_id,
                    &val_str,
                    &ind.unit,
                    status_str,
                    source,
                ])?;
                total_rows += 1;
            }
        }
        println!("[gdt-etl] Completed {}", ind.indicator_id);
    }

    wtr.flush()?;
    println!(
        "[gdt-etl] Done: {total_rows} rows written (World Bank live: {wb_hits}, IMF WEO fallback: {imf_hits})."
    );
    Ok(())
}
