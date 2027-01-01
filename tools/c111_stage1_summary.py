"""Summary of the rows of C111 stage 1 (ruling 137, section 5). Counts only, no judgement.

Usage: python -I tools/c111_stage1_summary.py ROWS MANIFEST FORMAL_RUN HELD DIAGNOSIS OUT
ROWS, MANIFEST and FORMAL_RUN: the files of the artifact; HELD: what
`write_the_held_sides` wrote; DIAGNOSIS: what `write_without_the_rate_limit` wrote.
"""
import collections
import hashlib
import json
import pathlib
import sys

SPLIT = ("fast_actuator", "ship_dry_kg", "full_thrust", "mass", "heavy_swing", "geometrically_impossible",
         "offset_sign", "force", "station", "crossflow", "flaps", "flap_angle", "downwash", "tail", "driven")
SPREAD = ("aside_of_without_wind_m", "aside_speed_m_s", "less_than_without_wind_kg", "offset_side_changes")
CORNER = ("fast_actuator", "full_thrust", "mass", "ship_dry_kg")
STAGED = "Some(HotStaging)"


def spread(values):
    x = sorted(v for v in values if v is not None)
    at = lambda share: x[int(share * (len(x) - 1))]
    return {"count": len(x), "least": x[0], "median": at(0.5), "p95": at(0.95), "most": x[-1]} if x else None


def passed(result):
    return result["verdict"] == "Passed"


def split(cases, bad, calm_bad, key):
    groups = collections.defaultdict(list)
    for base, case in cases.items():
        groups[key(case)].append(base)
    return [{"value": k, "combinations": len(g), "fail": len(bad & set(g)), "fail_without_wind": len(calm_bad & set(g))} for k, g in sorted(groups.items(), key=str)]


def diagnosis(rows):
    kinds = list(dict.fromkeys(r["row"]["kind"] for r in rows))
    good = lambda r, way: r[way]["ending"] == STAGED and r[way]["trim_share"] < 1.0
    ways = ("as_flown", "without", "no_tip")
    return [{
        "kind": kind, "flights": len(g), **{f"staged_with_trim_{w}": sum(good(r, w) for r in g) for w in ways},
        "first_at_rate_limit_s": spread([r["as_flown"]["first_at_rate_limit_s"] for r in g]),
        "past_10_deg_above_1_kpa": sum(r["as_flown"]["largest_alpha_above_1kpa_deg"] > 10.0 for r in g),
        "largest_alpha_above_1_kpa_deg": spread([r["as_flown"]["largest_alpha_above_1kpa_deg"] for r in g]),
    } for kind in kinds for g in [[r for r in rows if r["row"]["kind"] == kind]]]


def main(rows_path, manifest_path, formal_path, held_path, diagnosis_path, out_path):
    text = pathlib.Path(rows_path).read_bytes()
    manifest = json.loads(pathlib.Path(manifest_path).read_text())
    if hashlib.sha256(text).hexdigest() != manifest["rows_sha256"]:
        raise SystemExit("the rows are not those of the manifest")
    rows = [r for r in map(json.loads, text.splitlines()) if "result" in r]
    cases = {r["base"]: r["case"] for r in rows if "case" in r}
    calm = [r for r in rows if "case" in r]
    gusts = [r for r in rows if "case" not in r]
    bad = {r["base"] for r in rows if not passed(r["result"])}
    calm_bad = {r["base"] for r in calm if not passed(r["result"])}
    count = lambda some: dict(collections.Counter(r["result"]["verdict"] for r in some))
    held = json.loads(pathlib.Path(held_path).read_text())
    out = {
        "flag": manifest["flag"],
        "provenance": json.loads(pathlib.Path(formal_path).read_text()),
        "generator": "tools/c111_stage1_summary.py",
        "manifest": manifest,
        "flights": {"all": count(rows), "without_wind": count(calm), "day_wind_with_or_without_gust": count(gusts)},
        "combinations": {"all": len(cases), "fail": len(bad), "fail_without_wind": len(calm_bad),
                         "geometrically_possible": sum(not c["geometrically_impossible"] for c in cases.values()),
                         "fail_geometrically_possible": sum(not cases[b]["geometrically_impossible"] for b in bad)},
        "trim_exhausted_but_staged": sum(r["result"]["verdict"] == "TrimExhausted" and r["result"]["ending"] == "HotStaging" for r in rows),
        "by_input": {k: split(cases, bad, calm_bad, lambda c, k=k: c[k]) for k in SPLIT},
        "by_four_inputs": {"inputs": CORNER, "groups": split(cases, bad, calm_bad, lambda c: tuple(c[k] for k in CORNER))},
        "passed_in_wind": {k: spread([r["result"][k] for r in gusts if passed(r["result"]) and r["result"]["aside_speed_m_s"] is not None]) for k in SPREAD},
        "held_sides": [{"largest": h["largest"], **{k: h["flight"][k] for k in ("base", "gust_base_m", "thickness_m", "side")},
                        **{k: h["flight"]["result"][k] for k in ("verdict", "aside_of_without_wind_m", "aside_speed_m_s", "offset_side_changes", "at_limit_s")}} for h in held],
        "diagnosis_not_a_result": diagnosis(json.loads(pathlib.Path(diagnosis_path).read_text())),
    }
    pathlib.Path(out_path).write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")


if __name__ == "__main__":
    main(*sys.argv[1:])
