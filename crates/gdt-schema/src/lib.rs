use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SchemaError {
    #[error("Invalid ISO3 code '{0}': expected 3 uppercase ASCII letters")]
    InvalidIso3(String),
    #[error("Invalid ISO 4217 currency '{0}': expected 3 uppercase ASCII letters")]
    InvalidCurrency(String),
    #[error("Invalid source URL '{0}': must start with https://")]
    InvalidHttpsUrl(String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Iso3Code(String);

impl Iso3Code {
    pub fn parse(raw: impl Into<String>) -> Result<Self, SchemaError> {
        let s = raw.into();
        if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self(s))
        } else {
            Err(SchemaError::InvalidIso3(s))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for Iso3Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl<'de> Deserialize<'de> for Iso3Code {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CurrencyCode(String);

impl CurrencyCode {
    pub fn parse(raw: impl Into<String>) -> Result<Self, SchemaError> {
        let s = raw.into();
        if s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase()) {
            Ok(Self(s))
        } else {
            Err(SchemaError::InvalidCurrency(s))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl<'de> Deserialize<'de> for CurrencyCode {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct HttpsUrl(String);

impl HttpsUrl {
    pub fn parse(raw: impl Into<String>) -> Result<Self, SchemaError> {
        let s = raw.into();
        if s.starts_with("https://") && s.len() > 10 {
            Ok(Self(s))
        } else {
            Err(SchemaError::InvalidHttpsUrl(s))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl<'de> Deserialize<'de> for HttpsUrl {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum MinWageRegime {
    Statutory,
    CollectiveBargaining,
    Regional,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum DataStatus {
    Actual,
    Preliminary,
    Forecast,
    Estimated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum TaxModelKind {
    ExactRule,
    StandardBracket,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum PolicyCategory {
    IncomeTax,
    CorporateTax,
    Vat,
    MinWage,
    CentralBank,
    Crypto,
    Pandemic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Frequency {
    Annual,
    Quarterly,
    Monthly,
    Daily,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RelationType {
    DtaTaxTreaty,
    BilateralTrade,
    MigrationCorridor,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CofogBreakdown {
    pub health: u8,
    pub education: u8,
    pub defense: u8,
    pub social_other: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TierSummary {
    pub tier_1: usize,
    pub tier_2: usize,
    pub tier_3: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CountryManifestEntry {
    pub rank: u16,
    pub iso3: Iso3Code,
    pub iso2: String,
    pub name: String,
    pub name_tr: String,
    pub currency: CurrencyCode,
    pub region: String,
    pub tier: u8,
    pub min_wage_regime: MinWageRegime,
    pub reference_city: String,
    pub has_subnational_tax: bool,
    pub min_wage_usd_monthly: u32,
    pub avg_rent_usd_monthly: u32,
    pub cofog_spending_pct: CofogBreakdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Top100Manifest {
    pub manifest_version: String,
    pub baseline_year: u16,
    pub target_horizon: [u16; 2],
    pub total_countries: usize,
    pub tier_summary: TierSummary,
    pub countries: Vec<CountryManifestEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TaxBracket {
    pub up_to_local: Option<Decimal>,
    pub rate_pct: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct SocialSecurityRule {
    pub employee_rate_pct: Decimal,
    pub employer_rate_pct: Decimal,
    pub annual_cap_local: Option<Decimal>,
    pub expat_exempt: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TaxProfile {
    pub country_iso3: Iso3Code,
    pub tax_year: u16,
    pub currency: CurrencyCode,
    pub reference_city: String,
    pub model_kind: TaxModelKind,
    pub vat_standard_pct: Decimal,
    pub corporate_standard_pct: Decimal,
    pub dividend_withholding_pct: Decimal,
    pub capital_gains_pct: Decimal,
    pub crypto_tax_pct: Decimal,
    pub standard_deduction_local: Decimal,
    pub subnational_flat_pct: Decimal,
    pub income_brackets: Vec<TaxBracket>,
    pub social_security: SocialSecurityRule,
    pub source_url: HttpsUrl,
    pub effective_from: NaiveDate,
    pub data_status: DataStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PolicyEvent {
    pub event_id: String,
    pub country_iso3: Iso3Code,
    pub effective_date: NaiveDate,
    pub category: PolicyCategory,
    pub title: String,
    pub delta_summary: String,
    pub source_url: HttpsUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct TimeseriesObservation {
    pub country_iso3: Iso3Code,
    pub period: String,
    pub frequency: Frequency,
    pub indicator_id: String,
    pub value: Option<f64>,
    pub unit: String,
    pub data_status: DataStatus,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BilateralRelation {
    pub source_iso3: Iso3Code,
    pub target_iso3: Iso3Code,
    pub relation_type: RelationType,
    pub effective_year: u16,
    pub dividend_withholding_cap_pct: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BilateralNetwork {
    pub description: String,
    pub treaties: Vec<BilateralRelation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorSourceRef {
    pub provider: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorDef {
    pub indicator_id: String,
    pub domain: String,
    pub data_layer: String,
    pub value_type: String,
    pub unit: String,
    pub frequency: Frequency,
    pub primary_source: IndicatorSourceRef,
    pub fallback_source: IndicatorSourceRef,
    pub storage_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndicatorCatalog {
    pub catalog_version: String,
    pub baseline_year: u16,
    pub indicators: Vec<IndicatorDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FxRateTable {
    pub base_currency: CurrencyCode,
    pub as_of_date: NaiveDate,
    pub fx_basis: String,
    pub source_url: HttpsUrl,
    pub rates_local_per_usd: BTreeMap<String, Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CountryMacroSeries {
    pub years: Vec<u16>,
    pub gdp_bn: Vec<f64>,
    pub cpi_pct: Vec<f64>,
    pub cpi_index_2019: Vec<f64>,
    pub growth_pct: Vec<f64>,
    pub gov_spend_gdp: Vec<f64>,
    pub unemployment_pct: Vec<f64>,
    pub population_m: f64,
    #[serde(default)]
    pub gdp_per_capita_ppp: Vec<Option<f64>>,
    #[serde(default)]
    pub gov_debt_gdp: Vec<Option<f64>>,
    #[serde(default)]
    pub fiscal_balance_gdp: Vec<Option<f64>>,
    #[serde(default)]
    pub fx_reserves_bn: Vec<Option<f64>>,
    #[serde(default)]
    pub current_account_gdp: Vec<Option<f64>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum TaxCompetitiveness {
    High,
    Moderate,
    Complex,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum CryptoLegalStatus {
    LegalTaxFree,
    LegalRegulated,
    Restricted,
    Banned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum IncomeGroup {
    HighIncome,
    UpperMiddle,
    LowerMiddle,
    LowIncome,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct QualitativeProfile {
    pub country_iso3: Iso3Code,
    pub rule_of_law_score: f64,
    pub corruption_perception_cpi: u8,
    pub tax_competitiveness: TaxCompetitiveness,
    pub crypto_legal_status: CryptoLegalStatus,
    pub income_group: IncomeGroup,
    pub digital_nomad_visa: bool,
    pub summary_tr: String,
    pub source_url: HttpsUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualitativeDataset {
    pub schema_version: String,
    pub as_of_year: u16,
    pub methodology: String,
    pub profiles: Vec<QualitativeProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BilateralFlowEntry {
    pub source_iso3: Iso3Code,
    pub target_iso3: Iso3Code,
    pub relation_type: RelationType,
    pub year: u16,
    pub annual_volume_usd_bn: Option<f64>,
    pub migrant_stock_k: Option<f64>,
    pub primary_sector: String,
    pub source_url: HttpsUrl,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BilateralFlowsFile {
    pub description: String,
    pub flows: Vec<BilateralFlowEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalCache {
    pub schema_version: String,
    pub generated_at: String,
    pub baseline_year: u16,
    pub horizon: [u16; 2],
    pub total_countries: usize,
    pub tax_profiles_count: usize,
    pub fx_rates: FxRateTable,
    pub countries: Vec<CountryManifestEntry>,
    pub tax_profiles: BTreeMap<String, TaxProfile>,
    pub macro_series: BTreeMap<String, CountryMacroSeries>,
    pub policy_events: Vec<PolicyEvent>,
    pub treaties: Vec<BilateralRelation>,
    #[serde(default)]
    pub qualitative: BTreeMap<String, QualitativeProfile>,
    #[serde(default)]
    pub bilateral_flows: Vec<BilateralFlowEntry>,
}
