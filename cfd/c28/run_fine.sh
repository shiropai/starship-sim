#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
for M in "$@"; do
  d="$here/../runs/c28/fine_M$M"; mkdir -p "$d"; cp "$here/stack_axi_fine.su2" "$d/stack_axi.su2"
  sed "s/@MACH@/$M/; s/ITER= 20000/ITER= 40000/" "$here/euler_axi.cfg.template" > "$d/euler.cfg"
  (cd "$d" && "$here/../../tools/su2/bin/SU2_CFD" euler.cfg > log.txt 2>&1 || true)
  tail -1 "$d/history.csv" | awk -F, -v m=$M '{print "fine M", m, "iter", $3, "rms", $4, "CD", $9}'
done
