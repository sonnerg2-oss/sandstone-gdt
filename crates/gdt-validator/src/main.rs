use anyhow::{bail, Context, Result};
use gdt_schema::{
    BilateralNetwork, BilateralRelation, FxRateTable, IndicatorCatalog, PolicyEvent, TaxProfile,
    TimeseriesObservation, Top100Manifest,
};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;
use std::path::Path;

fn export_json_schemas() -> Result<()> {
    fs::create_dir_all("schemas/generated")?;
    let pairs = [
        ("tax_profile.generated.json", schemars::schema_for!(TaxProfile)),
        ("timeseries.generated.json", schemars::schema_for!(TimeseriesObservation)),
        ("policy_event.generated.json", schemars::schema_for!(PolicyEvent)),
        ("bilateral.generated.json", schemars::schema_for!(BilateralRelation)),
    ];
    for (fname, schema) in pairs {
        fs::write(Path::new("schemas/generated").join(fname), serde_json::to_string_pretty(&schema)?)?;
    }
    println!("[OK] Exported Rust-derived JSON Schemas into schemas/generated/");
    Ok(())
}

fn main() -> Result<()> {
    if env::args().any(|a| a == "--export-schemas") { return export_json_schemas(); }

    let manifest: Top100Manifest = serde_json::from_str(&fs::read_to_string("catalog/top100_manifest.json").context("Missing manifest")?)?;
    if manifest.countries.len() != 100 || manifest.total_countries != 100 { bail!("Manifest must contain 100 countries"); }
    let mut by_iso = HashMap::new();
    let (mut t1, mut t2, mut t3) = (0usize, 0usize, 0usize);
    for c in &manifest.countries {
        if by_iso.insert(c.iso3.as_str().to_string(), c).is_some() { bail!("Duplicate ISO3: {}", c.iso3); }
        let cofog_sum = c.cofog_spending_pct.health as u16 + c.cofog_spending_pct.education as u16 + c.cofog_spending_pct.defense as u16 + c.cofog_spending_pct.social_other as u16;
        if cofog_sum != 100 { bail!("{}: COFOG != 100", c.iso3); }
        match c.tier { 1 => t1 += 1, 2 => t2 += 1, 3 => t3 += 1, other => bail!("Invalid tier {other}") }
    }
    if t1 != manifest.tier_summary.tier_1 || t2 != manifest.tier_summary.tier_2 || t3 != manifest.tier_summary.tier_3 { bail!("tier_summary mismatch"); }
    println!("[OK] 1/7 Manifest validated: 100 unique ISO3 (Tier {t1}/{t2}/{t3}) + COFOG=100%.");

    let catalog: IndicatorCatalog = serde_json::from_str(&fs::read_to_string("catalog/indicators.json")?)?;
    let mut valid_indicators = HashSet::new();
    for ind in &catalog.indicators {
        if !Path::new(&ind.storage_path).exists() { bail!("Missing {}", ind.storage_path); }
        valid_indicators.insert(ind.indicator_id.clone());
    }
    println!("[OK] 2/7 Indicators catalog validated ({} indicators).", valid_indicators.len());

    let fx: FxRateTable = serde_json::from_str(&fs::read_to_string("data/fx/fx_rates_2026.json")?)?;
    for c in &manifest.countries {
        let rate = fx.rates_local_per_usd.get(c.currency.as_str()).with_context(|| format!("Missing FX {}", c.currency.as_str()))?;
        if *rate <= Decimal::ZERO { bail!("Non-positive FX"); }
    }
    println!("[OK] 3/7 FX rates validated for all 100 countries.");

    let mut validated_profiles = 0usize;
    for entry in fs::read_dir(Path::new("data/rules/taxes"))? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("json") { continue; }
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let profile: TaxProfile = serde_json::from_str(&fs::read_to_string(&path)?).with_context(|| format!("Invalid {:?}", path))?;
        if stem != profile.country_iso3.as_str() { bail!("Filename mismatch {:?}", path); }
        let m = by_iso.get(profile.country_iso3.as_str()).context("Unknown ISO3")?;
        if m.currency != profile.currency || m.reference_city != profile.reference_city { bail!("{}: manifest mismatch", profile.country_iso3); }
        if profile.income_brackets.is_empty() { bail!("{}: empty brackets", profile.country_iso3); }
        let mut prev: Option<Decimal> = None;
        for (idx, b) in profile.income_brackets.iter().enumerate() {
            let is_last = idx + 1 == profile.income_brackets.len();
            if b.rate_pct < Decimal::ZERO || b.rate_pct > dec!(100) { bail!("{}: bad rate", profile.country_iso3); }
            if is_last {
                if b.up_to_local.is_some() { bail!("{}: final bracket must be null", profile.country_iso3); }
            } else {
                let curr = b.up_to_local.context("Non-final bracket cannot be null")?;
                if curr <= Decimal::ZERO || prev.map(|p| curr <= p).unwrap_or(false) { bail!("{}: non-ascending", profile.country_iso3); }
                prev = Some(curr);
            }
        }
        validated_profiles += 1;
    }
    if validated_profiles != 100 { bail!("Expected 100 tax profiles, found {validated_profiles}"); }
    println!("[OK] 4/7 All 100/100 Tax Profiles validated.");

    let mut rdr = csv::Reader::from_path("data/timeseries/macro_long_2019_2026.csv")?;
    let mut ts_rows = 0usize;
    let mut ts_isos = HashSet::new();
    for rec in rdr.deserialize::<TimeseriesObservation>() {
        let obs = rec?;
        if !by_iso.contains_key(obs.country_iso3.as_str()) || !valid_indicators.contains(&obs.indicator_id) { bail!("Invalid ts row"); }
        ts_isos.insert(obs.country_iso3.as_str().to_string());
        ts_rows += 1;
    }
    if ts_isos.len() != 100 { bail!("Expected 100 countries in timeseries, found {}", ts_isos.len()); }
    println!("[OK] 5/7 Long-format timeseries validated: {ts_rows} rows covering all 100 countries.");

    let mut event_count = 0usize;
    for line in fs::read_to_string("data/events/policy_changes.jsonl")?.lines().filter(|l| !l.trim().is_empty()) {
        let ev: PolicyEvent = serde_json::from_str(line)?;
        if !by_iso.contains_key(ev.country_iso3.as_str()) { bail!("Unknown ISO3 in event"); }
        event_count += 1;
    }
    let network: BilateralNetwork = serde_json::from_str(&fs::read_to_string("data/networks/tax_treaties.json")?)?;
    for t in &network.treaties {
        if !by_iso.contains_key(t.source_iso3.as_str()) || !by_iso.contains_key(t.target_iso3.as_str()) { bail!("Unknown ISO3 in treaty"); }
    }
    println!("[OK] 6/7 Events ({event_count}) & Treaties ({}) validated.", network.treaties.len());

    if fs::read_to_string("design/sandstone-tokens.css")? != fs::read_to_string("web/styles/sandstone-tokens.css")? {
        bail!("Design token CSS mismatch");
    }
    println!("[OK] 7/7 Design tokens synced.");
    Ok(())
}
