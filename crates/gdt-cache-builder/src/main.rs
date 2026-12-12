use anyhow::{Context, Result};
use gdt_schema::{
    BilateralFlowsFile, BilateralNetwork, CountryMacroSeries, FxRateTable, PolicyEvent,
    QualitativeDataset, TaxProfile, TerminalCache, TimeseriesObservation, Top100Manifest,
};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

fn fill_debt_baseline(
    by_iso_ind: &mut BTreeMap<(String, String), BTreeMap<u16, f64>>,
    valid_isos: &HashSet<String>,
) -> usize {
    let path = Path::new("data/fallback/imf_weo_debt_2019_2026.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return 0;
    };
    let Ok(root) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return 0;
    };
    let years: Vec<u16> = root
        .get("years")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_u64().map(|y| y as u16))
                .collect()
        })
        .unwrap_or_else(|| (2019..=2026).collect());
    let mut filled = 0usize;
    if let Some(vals_obj) = root.get("values").and_then(|v| v.as_object()) {
        for (iso, arr_val) in vals_obj {
            if !valid_isos.contains(iso) {
                continue;
            }
            if let Some(arr) = arr_val.as_array() {
                let entry = by_iso_ind
                    .entry((iso.clone(), "fiscal.gov_debt_pct_gdp".to_string()))
                    .or_default();
                for (yr, num_val) in years.iter().zip(arr.iter()) {
                    if let Some(num) = num_val.as_f64() {
                        entry.entry(*yr).or_insert_with(|| {
                            filled += 1;
                            num
                        });
                    }
                }
            }
        }
    }
    filled
}

fn main() -> Result<()> {
    let manifest: Top100Manifest = serde_json::from_str(
        &fs::read_to_string("catalog/top100_manifest.json").context("Missing manifest")?,
    )?;
    let fx_rates: FxRateTable = serde_json::from_str(
        &fs::read_to_string("data/fx/fx_rates_2026.json").context("Missing FX")?,
    )?;
    let network: BilateralNetwork = serde_json::from_str(
        &fs::read_to_string("data/networks/tax_treaties.json").context("Missing treaties")?,
    )?;
    let valid_isos: HashSet<String> = manifest
        .countries
        .iter()
        .map(|c| c.iso3.as_str().to_string())
        .collect();

    let mut tax_profiles = BTreeMap::new();
    for entry in fs::read_dir(Path::new("data/rules/taxes"))? {
        let path = entry?.path();
        if path.extension().and_then(|s| s.to_str()) == Some("json") {
            let prof: TaxProfile = serde_json::from_str(&fs::read_to_string(&path)?)?;
            tax_profiles.insert(prof.country_iso3.as_str().to_string(), prof);
        }
    }

    let mut policy_events = Vec::new();
    for line in fs::read_to_string("data/events/policy_changes.jsonl")?
        .lines()
        .filter(|l| !l.trim().is_empty())
    {
        policy_events.push(serde_json::from_str::<PolicyEvent>(line)?);
    }

    let mut qualitative = BTreeMap::new();
    let qual_path = Path::new("data/qualitative/governance_2026.json");
    if qual_path.exists() {
        let raw = fs::read_to_string(qual_path)?;
        let dataset: QualitativeDataset = serde_json::from_str(&raw)?;
        for prof in dataset.profiles {
            let iso = prof.country_iso3.as_str().to_string();
            if valid_isos.contains(&iso) {
                qualitative.insert(iso, prof);
            }
        }
    }

    let mut bilateral_flows = Vec::new();
    let flows_path = Path::new("data/networks/bilateral_flows.json");
    if flows_path.exists() {
        let raw = fs::read_to_string(flows_path)?;
        let flows_file: BilateralFlowsFile = serde_json::from_str(&raw)?;
        for flow in flows_file.flows {
            if valid_isos.contains(flow.source_iso3.as_str())
                && valid_isos.contains(flow.target_iso3.as_str())
            {
                bilateral_flows.push(flow);
            }
        }
    }

    let mut by_iso_ind: BTreeMap<(String, String), BTreeMap<u16, f64>> = BTreeMap::new();
    let mut rdr = csv::Reader::from_path("data/timeseries/macro_long_2019_2026.csv")?;
    for rec in rdr.deserialize::<TimeseriesObservation>() {
        let obs = rec?;
        if let (Ok(yr), Some(val)) = (obs.period.parse::<u16>(), obs.value) {
            by_iso_ind
                .entry((obs.country_iso3.as_str().to_string(), obs.indicator_id))
                .or_default()
                .insert(yr, val);
        }
    }
    let debt_filled = fill_debt_baseline(&mut by_iso_ind, &valid_isos);

    let years: Vec<u16> = (2019..=2026).collect();
    let mut macro_series = BTreeMap::new();
    for c in &manifest.countries {
        let iso = c.iso3.as_str().to_string();
        let get_vec = |ind: &str, div: f64| -> Vec<f64> {
            let m = by_iso_ind.get(&(iso.clone(), ind.to_string()));
            years
                .iter()
                .map(|y| {
                    let v = m.and_then(|x| x.get(y)).copied().unwrap_or(0.0) / div;
                    (v * 100.0).round() / 100.0
                })
                .collect()
        };
        let get_opt_vec = |ind: &str, div: f64| -> Vec<Option<f64>> {
            let m = by_iso_ind.get(&(iso.clone(), ind.to_string()));
            years
                .iter()
                .map(|y| {
                    m.and_then(|x| x.get(y))
                        .copied()
                        .map(|raw| ((raw / div) * 100.0).round() / 100.0)
                })
                .collect()
        };
        let cpi_pct = get_vec("macro.inflation_cpi_pct", 1.0);
        let mut cpi_idx = vec![100.0];
        for &pct in cpi_pct.iter().skip(1) {
            let prev = *cpi_idx.last().unwrap_or(&100.0);
            cpi_idx.push(((prev * (1.0 + pct / 100.0)) * 10.0).round() / 10.0);
        }
        let pop_series = get_opt_vec("demographics.population_total", 1e6);
        let population_m = pop_series
            .iter()
            .rev()
            .flatten()
            .copied()
            .find(|&v| v > 0.0)
            .unwrap_or(0.0);

        let series = CountryMacroSeries {
            years: years.clone(),
            gdp_bn: get_vec("macro.gdp_nominal_usd", 1e9),
            cpi_pct,
            cpi_index_2019: cpi_idx,
            growth_pct: get_vec("macro.gdp_real_growth_pct", 1.0),
            gov_spend_gdp: get_vec("fiscal.gov_spending_pct_gdp", 1.0),
            unemployment_pct: get_vec("labor.unemployment_pct", 1.0),
            population_m,
            gdp_per_capita_ppp: get_opt_vec("macro.gdp_per_capita_ppp_usd", 1.0),
            gov_debt_gdp: get_opt_vec("fiscal.gov_debt_pct_gdp", 1.0),
            fiscal_balance_gdp: get_opt_vec("fiscal.fiscal_balance_pct_gdp", 1.0),
            fx_reserves_bn: get_opt_vec("monetary.fx_reserves_usd", 1e9),
            current_account_gdp: get_opt_vec("external.current_account_pct_gdp", 1.0),
        };
        macro_series.insert(iso, series);
    }

    let generated_at = fx_rates.as_of_date.to_string();
    let qual_count = qualitative.len();
    let flow_count = bilateral_flows.len();
    let cache = TerminalCache {
        schema_version: "2.2.0".to_string(),
        generated_at,
        baseline_year: manifest.baseline_year,
        horizon: manifest.target_horizon,
        total_countries: manifest.countries.len(),
        tax_profiles_count: tax_profiles.len(),
        fx_rates,
        countries: manifest.countries,
        tax_profiles,
        macro_series,
        policy_events,
        treaties: network.treaties,
        qualitative,
        bilateral_flows,
    };
    fs::create_dir_all("data/cache")?;
    fs::write(
        "data/cache/terminal_cache.v1.json",
        serde_json::to_string(&cache)?,
    )?;
    println!(
        "[gdt-cache-builder] Built cache ({} countries, {} profiles, {} gov, {} flows, {} debt pts, as_of: {}).",
        cache.total_countries,
        cache.tax_profiles_count,
        qual_count,
        flow_count,
        debt_filled,
        cache.generated_at
    );
    Ok(())
}
