#!/usr/bin/env python3
"""Convert normalized long-format macro CSV to ZSTD-compressed Apache Parquet for DuckDB-Wasm.
Coalesces missing fiscal.gov_debt_pct_gdp points from data/fallback/imf_weo_debt_2019_2026.json
so DuckDB-Wasm SQL queries have 100/100 country General Government Gross Debt coverage.
"""
import json
import os
import sys
import duckdb

CSV_PATH = sys.argv[1] if len(sys.argv) > 1 else "data/timeseries/macro_long_2019_2026.csv"
PARQUET_PATH = sys.argv[2] if len(sys.argv) > 2 else "data/timeseries/macro_long_2019_2026.parquet"
DEBT_FALLBACK_PATH = "data/fallback/imf_weo_debt_2019_2026.json"
MANIFEST_PATH = "catalog/top100_manifest.json"

if not os.path.exists(CSV_PATH):
    raise SystemExit(f"[export_parquet] Missing input CSV: {CSV_PATH}")

os.makedirs(os.path.dirname(PARQUET_PATH) or ".", exist_ok=True)

con = duckdb.connect()
con.execute(
    """
    CREATE TABLE raw_macro AS
    SELECT
        CAST(country_iso3 AS VARCHAR) AS country_iso3,
        CAST(period AS VARCHAR) AS period,
        CAST(frequency AS VARCHAR) AS frequency,
        CAST(indicator_id AS VARCHAR) AS indicator_id,
        TRY_CAST(NULLIF(CAST(value AS VARCHAR), '') AS DOUBLE) AS value,
        CAST(unit AS VARCHAR) AS unit,
        CAST(data_status AS VARCHAR) AS data_status,
        CAST(source AS VARCHAR) AS source
    FROM read_csv_auto(?, all_varchar=true, header=true)
    """,
    [CSV_PATH],
)

filled_count = 0
if os.path.exists(DEBT_FALLBACK_PATH):
    with open(DEBT_FALLBACK_PATH, "r", encoding="utf-8") as f:
        fb = json.load(f)
    valid_isos = None
    if os.path.exists(MANIFEST_PATH):
        with open(MANIFEST_PATH, "r", encoding="utf-8") as mf:
            valid_isos = {c["iso3"] for c in json.load(mf).get("countries", [])}
    years = fb.get("years", list(range(2019, 2027)))
    fb_rows = []
    for iso, arr in fb.get("values", {}).items():
        if valid_isos is not None and iso not in valid_isos:
            continue
        for yr, val in zip(years, arr):
            st = "actual" if yr <= 2024 else ("preliminary" if yr == 2025 else "forecast")
            fb_rows.append((iso, str(yr), "annual", "fiscal.gov_debt_pct_gdp", float(val), "pct_GDP", st, "IMF WEO"))
    con.execute(
        """
        CREATE TABLE debt_fb (
            country_iso3 VARCHAR,
            period VARCHAR,
            frequency VARCHAR,
            indicator_id VARCHAR,
            value DOUBLE,
            unit VARCHAR,
            data_status VARCHAR,
            source VARCHAR
        )
        """
    )
    con.executemany("INSERT INTO debt_fb VALUES (?, ?, ?, ?, ?, ?, ?, ?)", fb_rows)

    con.execute(
        """
        UPDATE raw_macro AS m
        SET value = fb.value, data_status = fb.data_status, source = fb.source
        FROM debt_fb AS fb
        WHERE m.country_iso3 = fb.country_iso3
          AND m.period = fb.period
          AND m.indicator_id = fb.indicator_id
          AND m.value IS NULL
        """
    )
    con.execute(
        """
        INSERT INTO raw_macro
        SELECT fb.*
        FROM debt_fb fb
        LEFT JOIN raw_macro m
          ON m.country_iso3 = fb.country_iso3
         AND m.period = fb.period
         AND m.indicator_id = fb.indicator_id
        WHERE m.country_iso3 IS NULL
        """
    )
    filled_count = con.execute(
        "SELECT COUNT(*) FROM raw_macro WHERE indicator_id = 'fiscal.gov_debt_pct_gdp' AND value IS NOT NULL"
    ).fetchone()[0]

con.execute(
    "COPY (SELECT * FROM raw_macro ORDER BY indicator_id, country_iso3, period) TO ? (FORMAT PARQUET, COMPRESSION ZSTD)",
    [PARQUET_PATH],
)
row_count = con.execute("SELECT COUNT(*) FROM read_parquet(?)", [PARQUET_PATH]).fetchone()[0]
csv_sz = os.path.getsize(CSV_PATH)
pq_sz = os.path.getsize(PARQUET_PATH)
ratio = (1.0 - pq_sz / max(csv_sz, 1)) * 100.0
print(
    f"[export_parquet] Wrote {PARQUET_PATH}: {row_count} rows (debt non-null: {filled_count}), "
    f"{pq_sz:,} bytes (vs {csv_sz:,} bytes CSV, -{ratio:.1f}%)."
)
