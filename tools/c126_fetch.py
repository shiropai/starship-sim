#!/usr/bin/env python3
"""C126 (D-20): pinned downloads for the terrain and Earth-look datasets.

Reads the `downloads` list of data/reference/c126/datasets.yaml. Each entry
pins a URL, a size in bytes and a SHA-256. Files go to a cache directory
outside git (default ~/.cache/starship-sim/c126); a file already in the cache
is kept only if its size and SHA-256 match. A mismatch is an error and the
bad file is removed, so a changed upstream file is never used silently.

  python3 tools/c126_fetch.py                       # terrain inputs (GLO-30, EGM2008)
  python3 tools/c126_fetch.py --dataset bmng        # Blue Marble NG (24 files, about 8 GB)
  python3 tools/c126_fetch.py --only bmng_200407_a1 # one entry
  python3 tools/c126_fetch.py --verify              # check the cache, download nothing

CI never runs this script (no large downloads in CI); the C126 test checks the
manifest and the committed reduced results only.
"""
from __future__ import annotations

import argparse
import hashlib
import os
import sys
import urllib.request

import yaml

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
MANIFEST = os.path.join(ROOT, "data", "reference", "c126", "datasets.yaml")
DEFAULT_SETS = ("glo30", "egm2008_grid")


def file_sha256(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for b in iter(lambda: fh.read(1 << 20), b""):
            h.update(b)
    return h.hexdigest()


def check(path: str, entry: dict) -> str | None:
    if not os.path.exists(path):
        return "missing"
    if os.path.getsize(path) != entry["bytes"]:
        return f"size {os.path.getsize(path)} != {entry['bytes']}"
    got = file_sha256(path)
    if got != entry["sha256"]:
        return f"sha256 {got} != {entry['sha256']}"
    return None


def download(entry: dict, path: str) -> None:
    tmp = path + ".part"
    h = hashlib.sha256()
    n = 0
    req = urllib.request.Request(entry["url"], headers={"User-Agent": "starship-sim-c126-fetch"})
    with urllib.request.urlopen(req, timeout=120) as resp, open(tmp, "wb") as out:
        while True:
            b = resp.read(1 << 20)
            if not b:
                break
            out.write(b)
            h.update(b)
            n += len(b)
    if n != entry["bytes"] or h.hexdigest() != entry["sha256"]:
        os.remove(tmp)
        raise SystemExit(f"{entry['id']}: downloaded {n} bytes, sha256 {h.hexdigest()}; "
                         f"manifest pins {entry['bytes']} bytes, {entry['sha256']}")
    os.replace(tmp, path)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", default=os.path.expanduser("~/.cache/starship-sim/c126"))
    ap.add_argument("--dataset", action="append", help="dataset id (repeatable); default glo30 and egm2008_grid")
    ap.add_argument("--only", action="append", help="download entry id (repeatable)")
    ap.add_argument("--verify", action="store_true", help="check cached files only")
    args = ap.parse_args()

    with open(MANIFEST, encoding="utf8") as fh:
        entries = yaml.safe_load(fh)["downloads"]
    if args.only:
        chosen = [e for e in entries if e["id"] in args.only]
        missing = set(args.only) - {e["id"] for e in chosen}
        if missing:
            raise SystemExit(f"unknown entries: {sorted(missing)}")
    else:
        sets = args.dataset or DEFAULT_SETS
        chosen = [e for e in entries if e["dataset"] in sets]
    os.makedirs(args.cache, exist_ok=True)
    bad = 0
    for e in chosen:
        path = os.path.join(args.cache, e["file"])
        problem = check(path, e)
        if problem is None:
            print(f"ok       {e['id']}")
            continue
        if args.verify:
            print(f"FAIL     {e['id']}: {problem}")
            bad += 1
            continue
        if problem != "missing":
            print(f"replace  {e['id']}: {problem}")
            os.remove(path)
        print(f"download {e['id']} ({e['bytes']} bytes)")
        download(e, path)
        print(f"ok       {e['id']}")
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
