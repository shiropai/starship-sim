#!/bin/sh
# C102 (Duet D-05): regenerate data/reports/c102_gnss_sensitivity.json.
# The computation lives in tests/checkpoints/C102_gnss_sensitivity.rs so that
# it uses the project's EKF; CI runs the same test without UPDATE_C102 and
# fails if the committed report differs from what the code produces.
set -eu
cd "$(dirname "$0")/../core"
UPDATE_C102=1 cargo test --release --test C102_gnss_sensitivity -- --nocapture
