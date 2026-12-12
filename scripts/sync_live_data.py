#!/usr/bin/env python3
"""Zero-dependency live data sync for Sandstone Top-100 (World Bank + IMF WEO + ECB Frankfurter).
Run: python3 scripts/sync_live_data.py
Requires only Python 3.9+ standard library (no pip install needed).
"""
import csv
import json
import sys
import time
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST_PATH = ROOT / "catalog/top100_manifest.json"
INDICATORS_PATH = ROOT / "catalog/indicators.json"
FX_PATH = ROOT / "data/fx/fx_rates_2026.json"
CSV_PATH = ROOT / "data/timeseries/macro_long_2019_2026.csv"
CACHE_PATH = ROOT / "data/cache/terminal_cache.v1.json"


def fetch_json(url: str, retries: int = 3):
    req = urllib.request.Request(url, headers={"User-Agent": "Sandstone-Live-Sync/1.0"})
    for attempt in range(1, retries + 1):
        try:
            with urllib.request.urlopen(req, timeout=30) as resp:
                return json.loads(resp.read().decode("utf-8"))
        except Exception as exc:
            if attempt == retries:
                raise
            print(f"[warn] attempt {attempt} failed for {url}: {exc}")
            time.sleep(0.5 * attempt)


def sync_ecb_fx():
    fx_data = json.loads(FX_PATH.read_text(encoding="utf-8"))
    print("[1/3] Fetching live ECB FX rates from api.frankfurter.app...")
    resp = fetch_json("https://api.frankfurter.app/latest?from=USD")
    if "date" in resp:
        fx_data["as_of_date"] = resp["date"]
    updated = 0
    for cur, val in resp.get("rates", {}).items():
        fx_data["rates_local_per_usd"][cur] = f"{float(val):.4f}"
        updated += 1
    FX_PATH.write_text(json.dumps(fx_data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"      -> Updated {updated} ECB currency rates (as of {fx_data['as_of_date']}).")
    return fx_data


def sync_worldbank_and_imf(manifest, catalog):
    iso_list = [c["iso3"] for c in manifest["countries"]]
    existing = {}
    if CSV_PATH.exists():
        with CSV_PATH.open("r", encoding="utf-8") as fh:
            for row in csv.DictReader(fh):
                existing[(row["country_iso3"], int(row["period"]), row["indicator_id"])] = row

    print("[2/3] Fetching live World Bank (2019-2026) + IMF WEO fallback...")
    wb_hits = 0
    imf_hits = 0
    out_rows = []
    series_map = {iso: {k: {} for k in ["gdp_bn", "cpi_pct", "growth_pct", "gov_spend_gdp", "unemployment_pct"]} for iso in iso_list}

    for ind in catalog["indicators"]:
        ind_id = ind["indicator_id"]
        wb_code = ind["primary_source"]["code"]
        wb_vals = {}
        for i in range(0, len(iso_list), 40):
            joined = ";".join(iso_list[i:i + 40])
            page = 1
            while True:
                url = f"https://api.worldbank.org/v2/country/{joined}/indicator/{wb_code}?date=2019:2026&format=json&per_page=1000&page={page}"
                payload = fetch_json(url)
                pages = int(payload[0].get("pages", 1)) if payload and isinstance(payload[0], dict) else 1
                for item in (payload[1] or []):
                    iso = item.get("countryiso3code")
                    val = item.get("value")
                    yr = item.get("date")
                    if iso in series_map and val is not None and yr and yr.isdigit():
                        wb_vals[(iso, int(yr))] = float(val)
                if page >= pages:
                    break
                page += 1

        imf_vals = {}
        if ind["fallback_source"]["provider"] == "IMF_WEO":
            imf_code = ind["fallback_source"]["code"]
            scale = 1e9 if ind_id == "macro.gdp_nominal_usd" else 1.0
            try:
                imf_json = fetch_json(f"https://www.imf.org/external/datamapper/api/v1/{imf_code}")
                vals_root = imf_json.get("values", {}).get(imf_code, {})
                for iso, yr_dict in vals_root.items():
                    if iso in series_map and isinstance(yr_dict, dict):
                        for yr_s, v in yr_dict.items():
                            if yr_s.isdigit() and 2019 <= int(yr_s) <= 2026 and v is not None:
                                imf_vals[(iso, int(yr_s))] = float(v) * scale
            except Exception as exc:
                print(f"      [warn] IMF WEO fallback skipped for {imf_code}: {exc}")

        for iso in iso_list:
            for yr in range(2019, 2027):
                if (iso, yr) in wb_vals:
                    val = wb_vals[(iso, yr)]
                    st = "actual" if yr <= 2024 else "preliminary"
                    src = "World Bank"
                    wb_hits += 1
                elif (iso, yr) in imf_vals:
                    val = imf_vals[(iso, yr)]
                    st = "actual" if yr <= 2024 else ("preliminary" if yr == 2025 else "forecast")
                    src = "IMF WEO"
                    imf_hits += 1
                else:
                    old = existing.get((iso, yr, ind_id))
                    val = float(old["value"]) if (old and old["value"]) else 0.0
                    st = old["data_status"] if old else "estimated"
                    src = old["source"] if old else "World Bank"

                out_rows.append([iso, str(yr), "annual", ind_id, f"{val:.2f}", ind["unit"], st, src])
                if ind_id == "macro.gdp_nominal_usd":
                    series_map[iso]["gdp_bn"][yr] = round(val / 1e9, 1)
                elif ind_id == "macro.inflation_cpi_pct":
                    series_map[iso]["cpi_pct"][yr] = round(val, 2)
                elif ind_id == "macro.gdp_real_growth_pct":
                    series_map[iso]["growth_pct"][yr] = round(val, 2)
                elif ind_id == "fiscal.gov_spending_pct_gdp":
                    series_map[iso]["gov_spend_gdp"][yr] = round(val, 2)
                elif ind_id == "labor.unemployment_pct":
                    series_map[iso]["unemployment_pct"][yr] = round(val, 2)
        print(f"      -> Synced {ind_id}")

    with CSV_PATH.open("w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh, lineterminator="\n")
        w.writerow(["country_iso3", "period", "frequency", "indicator_id", "value", "unit", "data_status", "source"])
        w.writerows(out_rows)
    print(f"      -> Wrote {len(out_rows)} rows (World Bank live: {wb_hits}, IMF WEO live: {imf_hits}).")
    return series_map


def rebuild_cache(fx_data, series_map):
    print("[3/3] Rebuilding data/cache/terminal_cache.v1.json...")
    cache = json.loads(CACHE_PATH.read_text(encoding="utf-8"))
    cache["generated_at"] = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    cache["fx_rates"] = fx_data
    years = list(range(2019, 2027))
    for iso, sdict in series_map.items():
        cpi_list = [sdict["cpi_pct"].get(y, 0.0) for y in years]
        cpi_idx = [100.0]
        for i in range(1, len(cpi_list)):
            cpi_idx.append(round(cpi_idx[-1] * (1.0 + cpi_list[i] / 100.0), 1))
        pop = cache.get("macro_series", {}).get(iso, {}).get("population_m", 0.0)
        cache["macro_series"][iso] = {
            "years": years,
            "gdp_bn": [sdict["gdp_bn"].get(y, 0.0) for y in years],
            "cpi_pct": cpi_list,
            "cpi_index_2019": cpi_idx,
            "growth_pct": [sdict["growth_pct"].get(y, 0.0) for y in years],
            "gov_spend_gdp": [sdict["gov_spend_gdp"].get(y, 0.0) for y in years],
            "unemployment_pct": [sdict["unemployment_pct"].get(y, 0.0) for y in years],
            "population_m": pop,
        }
    CACHE_PATH.write_text(json.dumps(cache, ensure_ascii=False), encoding="utf-8")
    print("      -> Done! Live World Bank + IMF WEO + ECB data is now active in terminal_cache.v1.json.")


def main():
    manifest = json.loads(MANIFEST_PATH.read_text(encoding="utf-8"))
    catalog = json.loads(INDICATORS_PATH.read_text(encoding="utf-8"))
    fx_data = sync_ecb_fx()
    series_map = sync_worldbank_and_imf(manifest, catalog)
    rebuild_cache(fx_data, series_map)


if __name__ == "__main__":
    try:
        main()
    except Exception as exc:
        print(f"[error] Live sync failed: {exc}", file=sys.stderr)
        sys.exit(1)
