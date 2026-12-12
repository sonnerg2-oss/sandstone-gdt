use gdt_schema::{FxRateTable, TaxBracket, TaxProfile};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("Negative monetary input is not allowed: {0}")]
    NegativeInput(Decimal),
    #[error("Missing FX rate for currency '{0}'")]
    MissingFxRate(String),
    #[error("FX rate for '{0}' must be strictly positive")]
    NonPositiveFxRate(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalSimulationInput {
    pub annual_gross_local: Decimal, pub is_expat: bool,
    pub cpi_index_2019: Decimal, pub annual_rent_local: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationResult {
    pub country_iso3: String, pub currency: String, pub annual_gross_local: Decimal,
    pub taxable_income_local: Decimal, pub income_tax_local: Decimal, pub subnational_tax_local: Decimal,
    pub employee_social_local: Decimal, pub employer_social_local: Decimal, pub annual_net_local: Decimal,
    pub real_net_2019_local: Decimal, pub disposable_after_rent_local: Decimal,
    pub effective_tax_rate_pct: Decimal, pub total_tax_wedge_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorporateSimulationResult {
    pub country_iso3: String, pub currency: String, pub annual_profit_local: Decimal,
    pub corporate_tax_local: Decimal, pub dividend_withholding_local: Decimal,
    pub net_retained_or_distributed_local: Decimal, pub effective_combined_rate_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapitalGainsResult {
    pub country_iso3: String, pub currency: String, pub asset_type: String,
    pub realized_gain_local: Decimal, pub tax_rate_pct: Decimal,
    pub tax_due_local: Decimal, pub net_gain_local: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsdComparisonRow {
    pub country_iso3: String, pub currency: String, pub fx_local_per_usd: Decimal,
    pub annual_gross_usd: Decimal, pub annual_net_usd: Decimal, pub annual_net_local: Decimal,
    pub effective_tax_rate_pct: Decimal, pub total_tax_wedge_pct: Decimal,
}

pub fn calculate_progressive_tax(taxable_income: Decimal, brackets: &[TaxBracket]) -> Decimal {
    if taxable_income <= Decimal::ZERO { return Decimal::ZERO; }
    let mut total_tax = Decimal::ZERO;
    let mut prev_limit = Decimal::ZERO;
    let hundred = dec!(100);
    for bracket in brackets {
        if taxable_income <= prev_limit { break; }
        let slice = match bracket.up_to_local {
            Some(limit) => taxable_income.min(limit) - prev_limit,
            None => taxable_income - prev_limit,
        };
        if slice > Decimal::ZERO { total_tax += slice * (bracket.rate_pct / hundred); }
        match bracket.up_to_local { Some(limit) => prev_limit = limit, None => break }
    }
    total_tax.round_dp(2)
}

pub fn simulate_personal_income(profile: &TaxProfile, input: &PersonalSimulationInput) -> Result<SimulationResult, EngineError> {
    if input.annual_gross_local < Decimal::ZERO { return Err(EngineError::NegativeInput(input.annual_gross_local)); }
    let hundred = dec!(100);
    let gross = input.annual_gross_local;
    let (emp_ss, er_ss) = if input.is_expat && profile.social_security.expat_exempt {
        (Decimal::ZERO, Decimal::ZERO)
    } else {
        let base = profile.social_security.annual_cap_local.map(|cap| gross.min(cap)).unwrap_or(gross);
        ((base * (profile.social_security.employee_rate_pct / hundred)).round_dp(2),
         (base * (profile.social_security.employer_rate_pct / hundred)).round_dp(2))
    };
    let taxable = (gross - emp_ss - profile.standard_deduction_local).max(Decimal::ZERO).round_dp(2);
    let pit = calculate_progressive_tax(taxable, &profile.income_brackets);
    let sub = (taxable * (profile.subnational_flat_pct / hundred)).round_dp(2);
    let ded = emp_ss + pit + sub;
    let net = (gross - ded).max(Decimal::ZERO).round_dp(2);
    let employer_cost = gross + er_ss;
    let eff = if gross > Decimal::ZERO { ((ded / gross) * hundred).round_dp(2) } else { Decimal::ZERO };
    let wedge = if employer_cost > Decimal::ZERO { (((ded + er_ss) / employer_cost) * hundred).round_dp(2) } else { Decimal::ZERO };
    let real_net = if input.cpi_index_2019 > Decimal::ZERO { (net * (hundred / input.cpi_index_2019)).round_dp(2) } else { net };
    Ok(SimulationResult {
        country_iso3: profile.country_iso3.as_str().to_string(), currency: profile.currency.as_str().to_string(),
        annual_gross_local: gross.round_dp(2), taxable_income_local: taxable, income_tax_local: pit,
        subnational_tax_local: sub, employee_social_local: emp_ss, employer_social_local: er_ss,
        annual_net_local: net, real_net_2019_local: real_net, disposable_after_rent_local: (net - input.annual_rent_local).round_dp(2),
        effective_tax_rate_pct: eff, total_tax_wedge_pct: wedge,
    })
}

pub fn simulate_corporate_profit(profile: &TaxProfile, annual_profit_local: Decimal, distribute_dividends: bool) -> Result<CorporateSimulationResult, EngineError> {
    if annual_profit_local < Decimal::ZERO { return Err(EngineError::NegativeInput(annual_profit_local)); }
    let hundred = dec!(100);
    let cit = (annual_profit_local * (profile.corporate_standard_pct / hundred)).round_dp(2);
    let after_cit = (annual_profit_local - cit).max(Decimal::ZERO);
    let div_wht = if distribute_dividends { (after_cit * (profile.dividend_withholding_pct / hundred)).round_dp(2) } else { Decimal::ZERO };
    let net = (after_cit - div_wht).round_dp(2);
    let eff = if annual_profit_local > Decimal::ZERO { (((cit + div_wht) / annual_profit_local) * hundred).round_dp(2) } else { Decimal::ZERO };
    Ok(CorporateSimulationResult {
        country_iso3: profile.country_iso3.as_str().to_string(), currency: profile.currency.as_str().to_string(),
        annual_profit_local: annual_profit_local.round_dp(2), corporate_tax_local: cit,
        dividend_withholding_local: div_wht, net_retained_or_distributed_local: net, effective_combined_rate_pct: eff,
    })
}

pub fn simulate_capital_gains(profile: &TaxProfile, realized_gain_local: Decimal, is_crypto: bool) -> Result<CapitalGainsResult, EngineError> {
    if realized_gain_local < Decimal::ZERO { return Err(EngineError::NegativeInput(realized_gain_local)); }
    let rate = if is_crypto { profile.crypto_tax_pct } else { profile.capital_gains_pct };
    let tax_due = (realized_gain_local * (rate / dec!(100))).round_dp(2);
    Ok(CapitalGainsResult {
        country_iso3: profile.country_iso3.as_str().to_string(), currency: profile.currency.as_str().to_string(),
        asset_type: if is_crypto { "crypto".to_string() } else { "equities".to_string() },
        realized_gain_local: realized_gain_local.round_dp(2), tax_rate_pct: rate,
        tax_due_local: tax_due, net_gain_local: (realized_gain_local - tax_due).max(Decimal::ZERO).round_dp(2),
    })
}

pub fn compare_countries_usd(profiles: &[TaxProfile], fx: &FxRateTable, annual_gross_usd: Decimal, is_expat: bool) -> Result<Vec<UsdComparisonRow>, EngineError> {
    if annual_gross_usd < Decimal::ZERO { return Err(EngineError::NegativeInput(annual_gross_usd)); }
    let mut rows = Vec::with_capacity(profiles.len());
    for profile in profiles {
        let cur = profile.currency.as_str();
        let rate = *fx.rates_local_per_usd.get(cur).ok_or_else(|| EngineError::MissingFxRate(cur.to_string()))?;
        if rate <= Decimal::ZERO { return Err(EngineError::NonPositiveFxRate(cur.to_string())); }
        let local_gross = (annual_gross_usd * rate).round_dp(2);
        let sim = simulate_personal_income(profile, &PersonalSimulationInput {
            annual_gross_local: local_gross, is_expat, cpi_index_2019: dec!(100), annual_rent_local: Decimal::ZERO,
        })?;
        rows.push(UsdComparisonRow {
            country_iso3: sim.country_iso3, currency: sim.currency, fx_local_per_usd: rate,
            annual_gross_usd: annual_gross_usd.round_dp(2), annual_net_usd: (sim.annual_net_local / rate).round_dp(2),
            annual_net_local: sim.annual_net_local, effective_tax_rate_pct: sim.effective_tax_rate_pct, total_tax_wedge_pct: sim.total_tax_wedge_pct,
        });
    }
    rows.sort_by(|a, b| b.annual_net_usd.cmp(&a.annual_net_usd));
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn test_progressive_brackets_exact() {
        let brackets = vec![
            TaxBracket { up_to_local: Some(dec!(100000)), rate_pct: dec!(15) },
            TaxBracket { up_to_local: Some(dec!(250000)), rate_pct: dec!(20) },
            TaxBracket { up_to_local: None, rate_pct: dec!(27) },
        ];
        assert_eq!(calculate_progressive_tax(dec!(300000), &brackets), dec!(58500.00));
    }

    #[test]
    fn test_all_100_profiles_multi_income_regression() {
        let fx: FxRateTable = serde_json::from_str(&fs::read_to_string(Path::new("../../data/fx/fx_rates_2026.json")).expect("fx")).expect("valid fx");
        let mut profiles = Vec::new();
        for entry in fs::read_dir(Path::new("../../data/rules/taxes")).expect("taxes dir") {
            let path = entry.unwrap().path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                let prof: TaxProfile = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
                assert!(simulate_corporate_profit(&prof, dec!(100000), true).unwrap().effective_combined_rate_pct <= dec!(100));
                assert!(simulate_capital_gains(&prof, dec!(50000), false).unwrap().net_gain_local <= dec!(50000));
                assert!(simulate_capital_gains(&prof, dec!(50000), true).unwrap().net_gain_local <= dec!(50000));
                profiles.push(prof);
            }
        }
        assert_eq!(profiles.len(), 100);
        for gross_usd in [dec!(25000), dec!(80000), dec!(250000)] {
            let cmp = compare_countries_usd(&profiles, &fx, gross_usd, false).unwrap();
            assert_eq!(cmp.len(), 100);
            for row in &cmp {
                assert!(row.annual_net_usd >= Decimal::ZERO && row.annual_net_usd <= gross_usd);
                assert!(row.effective_tax_rate_pct >= Decimal::ZERO && row.effective_tax_rate_pct <= dec!(100));
            }
        }
    }
}
