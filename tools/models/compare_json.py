"""Compare two model JSON files: same structure, numbers within 1e-6
(OpenCascade bounding boxes may differ in the last digits across platforms).
Usage: python -I tools/models/compare_json.py A.json B.json"""
import json
import sys


def same(a, b):
    if isinstance(a, dict):
        return isinstance(b, dict) and a.keys() == b.keys() and all(same(a[k], b[k]) for k in a)
    if isinstance(a, list):
        return isinstance(b, list) and len(a) == len(b) and all(same(x, y) for x, y in zip(a, b))
    if isinstance(a, (int, float)) and isinstance(b, (int, float)):
        return abs(a - b) <= 1e-6 * max(1.0, abs(a))
    return a == b


a, b = (json.load(open(p)) for p in sys.argv[1:3])
sys.exit(0 if same(a, b) else f"{sys.argv[1]} differs from {sys.argv[2]}")
