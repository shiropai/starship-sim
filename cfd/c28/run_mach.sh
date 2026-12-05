#!/bin/sh
# Run the axisymmetric Euler case at each Mach number into cfd/runs/c28/M<mach>.
set -e
here=$(cd "$(dirname "$0")" && pwd)
for M in "$@"; do
  d="$here/../runs/c28/M$M"; mkdir -p "$d"; cp "$here/stack_axi.su2" "$d/"
  sed "s/@MACH@/$M/" "$here/euler_axi.cfg.template" > "$d/euler.cfg"
  (cd "$d" && "$here/../../tools/su2/bin/SU2_CFD" euler.cfg > log.txt 2>&1 || true)
  tail -1 "$d/history.csv" | awk -F, -v m=$M '{print "M", m, "iter", $3, "rms", $4, "CD", $9}'
done
