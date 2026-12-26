#!/bin/sh
# C105 (Duet D-108): regenerate data/reports/c105_entry_site_density.json.
# The grid comes from tools/c105_entry_site_density.py (needs Natural Earth's
# ne_10m_land.zip, see data/reference/ocean_limits/natural_earth.json); the
# densities use the project's NRLMSISE-00 in
# tests/checkpoints/C105_entry_site_density.rs. CI runs the same test without
# UPDATE_C105_ENTRY_SITE and fails if the committed report differs.
set -eu
cd "$(dirname "$0")/../core"
UPDATE_C105_ENTRY_SITE=1 cargo test --release --test C105_entry_site_density -- --nocapture
