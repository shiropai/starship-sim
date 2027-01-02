"""Summary of the rows of C111 stage 1 (rulings 137, section 5, and 150). Counts only, no judgement.

Usage: python -I tools/c111_stage1_summary.py ROWS MANIFEST FORMAL_RUN OUT [--held HELD] [--gains GAINS] [--diagnosis DIAGNOSIS]
       python -I tools/c111_stage1_summary.py --check
ROWS, MANIFEST and FORMAL_RUN: the files of the artifact; HELD: what
`write_the_held_sides` wrote; GAINS: what `write_the_check_of_the_gains` wrote;
DIAGNOSIS: what `write_without_the_rate_limit` wrote.
"""
import argparse
import collections
import hashlib
import json
import pathlib
import tempfile

SPLIT = ("fast_actuator", "ship_dry_kg", "full_thrust", "mass", "heavy_swing", "geometrically_impossible",
         "offset_sign", "force", "station", "crossflow", "flaps", "flap_angle", "downwash", "tail", "driven")
SPREAD = ("aside_of_without_wind_m", "aside_speed_m_s", "less_than_without_wind_kg", "offset_side_changes")
CORNER = ("fast_actuator", "full_thrust", "mass", "ship_dry_kg")
LIMITS = ("at_rate_limit_s", "at_limit_s")
# of the roll, and of one engine with all three axes together (ruling 156); rows before it have none
ROLL = ("roll_at_rate_limit_s", "swing_rate_share")
MOST_SHOWN = 10
STAGED = "Some(HotStaging)"
BEFORE = "failed before"
STEEP = {"below_mach_0_4": 19.9, "from_mach_0_4": 10.0}  # [deg]: the linear margins go up to here (ruling 153, section 4)


def spread(values):
    x = sorted(v for v in values if v is not None)
    at = lambda share: x[int(share * (len(x) - 1))]
    return {"count": len(x), "least": x[0], "median": at(0.5), "p95": at(0.95), "most": x[-1]} if x else None


def passed(result):
    return result["verdict"] == "Passed"


def at_limits(rows, cases, place):
    """How long the flights are at the limit of the rate and of the angle (ruling 148, section 4)."""
    some = [r for r in rows if r["result"].get(place) is not None]
    if not some:
        return None
    of = lambda g: [r["result"][place] for r in g]
    cells = collections.defaultdict(list)
    for row in some:
        cells[tuple(cases[row["base"]][k] for k in CORNER)].append(row)
    parts = {"all": some, "without_wind": [r for r in some if "case" in r], "day_wind_with_or_without_gust": [r for r in some if "case" not in r],
             "passed": [r for r in some if passed(r["result"])], "not_passed": [r for r in some if not passed(r["result"])]}
    return {
        "flights": {name: {**(spread(of(g)) or {}), "count": len(g), "ever": sum(v > 0.0 for v in of(g))} for name, g in parts.items()},
        "by_four_inputs": {"inputs": CORNER, "groups": [{"value": k, "ever": sum(v > 0.0 for v in of(g)), **spread(of(g))} for k, g in sorted(cells.items(), key=str)]},
        "longest": [{**{k: r.get(k) for k in ("base", "gust_base_m", "thickness_m")}, place: r["result"][place], "verdict": r["result"]["verdict"]}
                    for r in sorted(some, key=lambda r: -r["result"][place])[:MOST_SHOWN]],
    }


def steep(rows):
    """Largest angles of attack above 1 kPa, and the flights with one that the linear margins do not cover."""
    out = {}
    for side, most in STEEP.items():
        seen = [(r["result"]["alpha_above_1_kpa_deg_mach"][side], r) for r in rows if (r["result"].get("alpha_above_1_kpa_deg_mach") or {}).get(side)]
        top = max(seen, key=lambda x: x[0][0], default=None)
        out[side] = {"covered_to_deg": most, "flights": spread([a[0] for a, _ in seen]), "past_it": sum(a[0] > most for a, _ in seen),
                     "largest": top and {"alpha_deg": top[0][0], "mach": top[0][1], **{k: top[1].get(k) for k in ("base", "gust_base_m", "thickness_m")}, "verdict": top[1]["result"]["verdict"]}}
    return out


def gains(rows):
    """The flights again with both gains a factor smaller or larger: how many passed, and those that did not."""
    ways = list(dict.fromkeys((r["way"], r["cell"] == BEFORE, r["must_pass"], r["again"]["factor"]) for r in rows))
    of = lambda way: [r for r in rows if (r["way"], r["cell"] == BEFORE, r["must_pass"], r["again"]["factor"]) == way]
    show = lambda r: {"way": r["way"], "must_pass": r["must_pass"], "cell": r["cell"], "factor": r["again"]["factor"], "base": r["again"]["flight"]["base"], "verdict": r["again"]["flight"]["result"]["verdict"]}
    return {"flights": len(rows), "passed": sum(r["again"]["passed"] for r in rows), "must_pass_but_did_not": sum(r["must_pass"] and not r["again"]["passed"] for r in rows), "not_passed": [show(r) for r in rows if not r["again"]["passed"]],
            "by_way": [{"way": way[0], "failed_before": way[1], "must_pass": way[2], "factor": way[3], "flights": len(g), "passed": sum(r["again"]["passed"] for r in g), **{k: spread([r["again"]["flight"]["result"][k] for r in g]) for k in LIMITS}}
                       for way in ways for g in [of(way)]]}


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


def summary(rows_path, manifest_path, formal_path, held_path=None, gains_path=None, diagnosis_path=None):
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
    read = lambda path: json.loads(pathlib.Path(path).read_text())
    out = {
        "flag": manifest["flag"],
        "provenance": read(formal_path),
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
        "at_the_limits": {k: at_limits(rows, cases, k) for k in LIMITS},
        "alpha_above_1_kpa": steep(rows),
        "reach_share": spread([r["result"].get("reach_share") for r in rows]),
        "roll_listed_only": {k: spread([r["result"].get(k) for r in rows]) for k in ROLL},
        "at_both_stops": sum(bool(r["result"].get("both_stops")) for r in rows),
    }
    if held_path:
        out["held_sides"] = [{"largest": h["largest"], **{k: h["flight"][k] for k in ("base", "gust_base_m", "thickness_m", "side")},
                              **{k: h["flight"]["result"][k] for k in ("verdict", "aside_of_without_wind_m", "aside_speed_m_s", "offset_side_changes", "at_limit_s")}} for h in read(held_path)]
    if gains_path:
        out["other_gains"] = gains(read(gains_path))
    if diagnosis_path:
        out["diagnosis_not_a_result"] = diagnosis(read(diagnosis_path))
    return out


def check():
    """Made-up rows: the counts are those put in, and rows of another manifest are refused."""
    result = lambda verdict, rate, angle, both=False: {"verdict": verdict, "ending": "HotStaging", "at_rate_limit_s": rate, "at_limit_s": angle, "both_stops": both, "reach_share": 0.5, "roll_at_rate_limit_s": 2.0 * angle, "swing_rate_share": 1.0, "alpha_above_1_kpa_deg_mach": {"below_mach_0_4": [20.0, 0.1] if both else None, "from_mach_0_4": [5.0, 1.0]}, **{k: 1.0 for k in SPREAD}}
    case = lambda fast: {**{k: 0 for k in SPLIT}, "fast_actuator": fast, "geometrically_impossible": False}
    rows = [{"count": 2}, {"base": 0, "case": case(False), "result": result("Passed", 0.0, 0.0)}, {"base": 1, "case": case(True), "result": result("Passed", 0.5, 0.0)},
            {"base": 0, "gust_base_m": 0.0, "thickness_m": 300.0, "result": result("BothStops", 3.0, 1.5, True)}, {"base": 1, "chosen": []}, {"base": 1, "gust_base_m": 9.0, "thickness_m": 300.0, "result": result("Passed", 1.0, 0.0)}]
    text = "".join(json.dumps(r) + "\n" for r in rows)
    again = lambda factor, ok, must=True: {"way": "a way", "must_pass": must, "cell": "a", "again": {"factor": factor, "passed": ok, "flight": {"base": 0, "result": result("Passed" if ok else "OutsideTables", 2.0 * factor, 0.0)}}}
    with tempfile.TemporaryDirectory() as folder:
        files = {name: pathlib.Path(folder, name) for name in ("rows", "manifest", "formal", "gains")}
        files["rows"].write_text(text)
        files["manifest"].write_text(json.dumps({"flag": "made up", "rows_sha256": hashlib.sha256(text.encode()).hexdigest()}))
        files["formal"].write_text("{}")
        files["gains"].write_text(json.dumps([again(0.708, True), again(1.413, True), again(1.413, False), again(1.0, False, False)]))
        out = summary(files["rows"], files["manifest"], files["formal"], gains_path=files["gains"])
        rate, angle = (out["at_the_limits"][k] for k in LIMITS)
        assert rate["flights"]["all"] == {"count": 4, "least": 0.0, "median": 0.5, "p95": 1.0, "most": 3.0, "ever": 3}
        assert (rate["flights"]["without_wind"]["most"], rate["flights"]["passed"]["most"], rate["flights"]["not_passed"]["most"]) == (0.5, 1.0, 3.0)
        assert [(r["base"], r["verdict"]) for r in rate["longest"]][:2] == [(0, "BothStops"), (1, "Passed")]
        assert [(g["value"][0], g["ever"], g["most"]) for g in rate["by_four_inputs"]["groups"]] == [(False, 1, 3.0), (True, 2, 1.0)]
        assert angle["flights"]["all"]["ever"] == 1 and angle["flights"]["passed"]["ever"] == 0 and out["at_both_stops"] == 1
        assert (out["roll_listed_only"]["roll_at_rate_limit_s"]["most"], out["roll_listed_only"]["swing_rate_share"]["most"]) == (3.0, 1.0)
        assert out["flights"]["all"] == {"Passed": 3, "BothStops": 1} and out["combinations"]["fail"] == 1
        other = out["other_gains"]
        assert (other["flights"], other["passed"], other["must_pass_but_did_not"], [g["passed"] for g in other["by_way"]]) == (4, 2, 1, [1, 1, 0])
        assert [r["factor"] for r in other["not_passed"]] == [1.413, 1.0]
        below, above = out["alpha_above_1_kpa"].values()
        assert (below["past_it"], below["flights"]["count"], below["largest"]["mach"], above["past_it"], above["flights"]["count"]) == (1, 1, 0.1, 0, 4)
        files["rows"].write_text(text + "\n")
        try:
            summary(files["rows"], files["manifest"], files["formal"])
        except SystemExit:
            print("ok")
            return
    raise AssertionError("rows of another manifest were taken")


def main():
    take = argparse.ArgumentParser()
    take.add_argument("files", nargs="*", metavar="ROWS MANIFEST FORMAL_RUN OUT")
    for name in ("held", "gains", "diagnosis"):
        take.add_argument(f"--{name}")
    take.add_argument("--check", action="store_true")
    a = take.parse_args()
    if a.check:
        return check()
    if len(a.files) != 4:
        take.error("ROWS MANIFEST FORMAL_RUN OUT")
    out = summary(*a.files[:3], a.held, a.gains, a.diagnosis)
    pathlib.Path(a.files[3]).write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")


if __name__ == "__main__":
    main()
