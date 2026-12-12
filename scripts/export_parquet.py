#!/usr/bin/env python3
"""Convert normalized long-format macro CSV to ZSTD-compressed Apache Parquet for DuckDB-Wasm."""
import os
import sys
import duckdb

CSV_PATH = sys.argv[1] if len(sys.argv) > 1 else "data/timeseries/macro_long_2019_2026.csv"
PARQUET_PATH = sys.argv[2] if len(sys.argv) > 2 else "data/timeseries/macro_long_2019_2026.parquet"

if not os.path.exists(CSV_PATH):
    raise SystemExit(f"[export_parquet] Missing input CSV: {CSV_PATH}")

os.makedirs(os.path.dirname(PARQUET_PATH) or ".", exist_ok=True)

con = duckdb.connect()
con.execute(
    """
    COPY (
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
    ) TO ? (FORMAT PARQUET, COMPRESSION ZSTD)
    """,
    [CSV_PATH, PARQUET_PATH],
)
row_count = con.execute("SELECT COUNT(*) FROM read_parquet(?)", [PARQUET_PATH]).fetchone()[0]
csv_sz = os.path.getsize(CSV_PATH)
pq_sz = os.path.getsize(PARQUET_PATH)
ratio = (1.0 - pq_sz / max(csv_sz, 1)) * 100.0
print(f"[export_parquet] Wrote {PARQUET_PATH}: {row_count} rows, {pq_sz:,} bytes (vs {csv_sz:,} bytes CSV, -{ratio:.1f}%).")
