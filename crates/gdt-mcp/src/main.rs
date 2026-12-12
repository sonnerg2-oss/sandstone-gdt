use anyhow::Result;
use gdt_schema::TerminalCache;
use gdt_tax_engine::{compare_countries_usd, simulate_personal_income, PersonalSimulationInput};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

fn handle_tool_call(cache: &TerminalCache, name: &str, args: &Value) -> Value {
    match name {
        "get_country_profile" => {
            let iso = args.get("iso3").and_then(|v| v.as_str()).unwrap_or("TUR").to_uppercase();
            let country = cache.countries.iter().find(|c| c.iso3.as_str() == iso);
            json!({ "country": country, "tax_profile": cache.tax_profiles.get(&iso), "macro_2019_2026": cache.macro_series.get(&iso) })
        }
        "simulate_personal_tax" => {
            let iso = args.get("iso3").and_then(|v| v.as_str()).unwrap_or("TUR").to_uppercase();
            let gross_usd = args.get("annual_gross_usd").and_then(|v| v.as_f64()).unwrap_or(60000.0);
            let is_expat = args.get("is_expat").and_then(|v| v.as_bool()).unwrap_or(false);
            if let Some(prof) = cache.tax_profiles.get(&iso) {
                let fx = cache.fx_rates.rates_local_per_usd.get(prof.currency.as_str()).copied().unwrap_or(dec!(1));
                let local_gross = Decimal::from_str(&format!("{gross_usd:.2}")).unwrap_or(dec!(60000)) * fx;
                match simulate_personal_income(prof, &PersonalSimulationInput {
                    annual_gross_local: local_gross, is_expat, cpi_index_2019: dec!(100), annual_rent_local: dec!(0),
                }) { Ok(res) => json!(res), Err(e) => json!({ "error": e.to_string() }) }
            } else { json!({ "error": format!("Unknown ISO3: {iso}") }) }
        }
        "compare_countries_usd" => {
            let gross_usd = args.get("annual_gross_usd").and_then(|v| v.as_f64()).unwrap_or(80000.0);
            let is_expat = args.get("is_expat").and_then(|v| v.as_bool()).unwrap_or(false);
            let isos: Vec<String> = args.get("iso3_list").and_then(|v| v.as_array())
                .map(|arr| arr.iter().filter_map(|x| x.as_str().map(|s| s.to_uppercase())).collect())
                .unwrap_or_else(|| vec!["TUR".into(), "DEU".into(), "ARE".into(), "USA".into()]);
            let profiles: Vec<_> = isos.iter().filter_map(|k| cache.tax_profiles.get(k).cloned()).collect();
            let gross_dec = Decimal::from_str(&format!("{gross_usd:.2}")).unwrap_or(dec!(80000));
            match compare_countries_usd(&profiles, &cache.fx_rates, gross_dec, is_expat) {
                Ok(rows) => json!(rows), Err(e) => json!({ "error": e.to_string() })
            }
        }
        _ => json!({ "error": format!("Unknown tool: {name}") }),
    }
}

fn main() -> Result<()> {
    let cache: TerminalCache = serde_json::from_str(&fs::read_to_string("data/cache/terminal_cache.v1.json")?)?;
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() { continue; }
        let req: Value = match serde_json::from_str(&line) { Ok(v) => v, Err(_) => continue };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let result = match method {
            "initialize" => json!({ "protocolVersion": "2024-11-05", "serverInfo": { "name": "sandstone-gdt-mcp", "version": env!("CARGO_PKG_VERSION") }, "capabilities": { "tools": {} } }),
            "tools/list" => json!({ "tools": [
                { "name": "get_country_profile", "description": "Get Top 100 country macro 2019-2026 & tax rules by ISO3" },
                { "name": "simulate_personal_tax", "description": "Calculate progressive net income via Rust Decimal engine" },
                { "name": "compare_countries_usd", "description": "Rank multiple countries by net take-home pay in USD" }
            ]}),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let out = handle_tool_call(&cache, params.get("name").and_then(|n| n.as_str()).unwrap_or(""), &params.get("arguments").cloned().unwrap_or(Value::Null));
                json!({ "content": [{ "type": "text", "text": serde_json::to_string_pretty(&out)? }] })
            }
            _ => json!({ "error": format!("Unsupported method: {method}") }),
        };
        writeln!(stdout, "{}", serde_json::to_string(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))?)?;
        stdout.flush()?;
    }
    Ok(())
}
