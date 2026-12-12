use gdt_schema::{FxRateTable, TaxProfile};
use gdt_tax_engine::{
    compare_countries_usd, simulate_capital_gains, simulate_corporate_profit,
    simulate_personal_income, PersonalSimulationInput,
};
use rust_decimal::Decimal;
use std::str::FromStr;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn init_panic_hook() { console_error_panic_hook::set_once(); }

#[wasm_bindgen]
pub fn engine_version() -> String { format!("Rust WASM v{} (Canlı)", env!("CARGO_PKG_VERSION")) }

#[wasm_bindgen]
pub fn simulate_tax_json(profile_json: &str, annual_gross_str: &str, is_expat: bool, cpi_index_2019_str: &str, annual_rent_str: &str) -> Result<String, JsValue> {
    let profile: TaxProfile = serde_json::from_str(profile_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let gross = Decimal::from_str(annual_gross_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let cpi = Decimal::from_str(cpi_index_2019_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let rent = Decimal::from_str(annual_rent_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = simulate_personal_income(&profile, &PersonalSimulationInput {
        annual_gross_local: gross, is_expat, cpi_index_2019: cpi, annual_rent_local: rent,
    }).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn simulate_corporate_json(profile_json: &str, annual_profit_str: &str, distribute_dividends: bool) -> Result<String, JsValue> {
    let profile: TaxProfile = serde_json::from_str(profile_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let profit = Decimal::from_str(annual_profit_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = simulate_corporate_profit(&profile, profit, distribute_dividends).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn simulate_capital_gains_json(profile_json: &str, realized_gain_str: &str, is_crypto: bool) -> Result<String, JsValue> {
    let profile: TaxProfile = serde_json::from_str(profile_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let gain = Decimal::from_str(realized_gain_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = simulate_capital_gains(&profile, gain, is_crypto).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[wasm_bindgen]
pub fn compare_countries_json(profiles_json: &str, fx_table_json: &str, annual_gross_usd_str: &str, is_expat: bool) -> Result<String, JsValue> {
    let profiles: Vec<TaxProfile> = serde_json::from_str(profiles_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let fx: FxRateTable = serde_json::from_str(fx_table_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let gross_usd = Decimal::from_str(annual_gross_usd_str).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let rows = compare_countries_usd(&profiles, &fx, gross_usd, is_expat).map_err(|e| JsValue::from_str(&e.to_string()))?;
    serde_json::to_string(&rows).map_err(|e| JsValue::from_str(&e.to_string()))
}
