#!/usr/bin/env python3
"""Downloads Indonesia's administrative regions from https://wilayah.id and
writes them to migration/data/id_regions.tsv.gz, the file the
`seed_indonesia_regions` migration embeds.

Source data: Kepmendagri No 300.2.2-2138 Tahun 2025 (github.com/cahyadsn/wilayah).
It has codes and names only, so regions carry no postal codes.

Responses are cached in `.cache/wilayah/`, so a run that fails (the site
times out now and then) resumes where it stopped when started again.

Usage: python3 scripts/fetch_wilayah.py [--villages] [output]
Each line of the output is `<level>\t<code>\t<name>`, parents before children,
level 1 = province, 2 = regency/city, 3 = district (kecamatan), 4 = village.
Villages are about 83,000 rows and one request per district, so they are only
fetched with `--villages`.
"""
import gzip
import json
import sys
import threading
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BASE = "https://wilayah.id/api"
WORKERS = 6
RETRIES = 8
CACHE = Path(".cache/wilayah")

_done = 0
_lock = threading.Lock()


def get(path):
    """The `data` of one API response, from the cache when already fetched."""
    global _done
    cached = CACHE / f"{path.replace('/', '_')}.json"
    if cached.exists():
        data = json.loads(cached.read_text())
    else:
        data = fetch(path)
        cached.write_text(json.dumps(data))
    with _lock:
        _done += 1
        if _done % 500 == 0:
            print(f"  {_done} requests done", file=sys.stderr, flush=True)
    return data


def fetch(path):
    for attempt in range(RETRIES):
        try:
            with urllib.request.urlopen(f"{BASE}/{path}.json", timeout=30) as res:
                return json.load(res)["data"]
        except urllib.error.HTTPError as err:
            if err.code == 404:  # nothing below this region
                return []
            if attempt == RETRIES - 1:
                raise
        except Exception:
            if attempt == RETRIES - 1:
                raise
        time.sleep(min(2**attempt, 30))


def children(level, parents, pool):
    """Fetches the next level for every parent code, keeping parent order."""
    path = {2: "regencies", 3: "districts", 4: "villages"}[level]
    return [
        (parent, rows)
        for parent, rows in zip(parents, pool.map(lambda c: get(f"{path}/{c}"), parents))
    ]


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    with_villages = "--villages" in sys.argv[1:]
    out = args[0] if args else "migration/data/id_regions.tsv.gz"
    CACHE.mkdir(parents=True, exist_ok=True)
    lines = []
    with ThreadPoolExecutor(WORKERS) as pool:
        provinces = get("provinces")
        for p in provinces:
            lines.append((1, p["code"], p["name"]))
        regencies = children(2, [p["code"] for p in provinces], pool)
        regency_codes = []
        for _, rows in regencies:
            for r in rows:
                lines.append((2, r["code"], r["name"]))
                regency_codes.append(r["code"])
        print(f"{len(provinces)} provinces, {len(regency_codes)} regencies", file=sys.stderr)
        districts = children(3, regency_codes, pool)
        district_codes = []
        for _, rows in districts:
            for r in rows:
                lines.append((3, r["code"], r["name"]))
                district_codes.append(r["code"])
        print(f"{len(district_codes)} districts", file=sys.stderr)
        if with_villages:
            villages = children(4, district_codes, pool)
            count = 0
            for _, rows in villages:
                for r in rows:
                    lines.append((4, r["code"], r["name"]))
                    count += 1
            print(f"{count} villages", file=sys.stderr)

    # Parents before children, so the migration can resolve each parent id.
    lines.sort(key=lambda l: (l[0], l[1]))
    with gzip.open(out, "wt", encoding="utf-8", compresslevel=9) as f:
        for level, code, name in lines:
            assert "\t" not in name and "\n" not in name
            f.write(f"{level}\t{code}\t{name}\n")
    print(f"wrote {len(lines)} regions to {out}", file=sys.stderr)


if __name__ == "__main__":
    main()
