#!/bin/sh
# Ogive-nose stack: run each Mach on mesh refinement F (1 or 2).
here=$(cd "$(dirname "$0")" && pwd)
F=$1; shift
gmsh "$here/stack_ogive.geo" -2 -setnumber F $F -format su2 -o "$here/stack_ogive_F$F.su2" > /dev/null 2>&1
for M in "$@"; do
  d="$here/../runs/c28/ogive_F${F}_M$M"; mkdir -p "$d"; cp "$here/stack_ogive_F$F.su2" "$d/stack_axi.su2"
  sed "s/@MACH@/$M/; s/ITER= 20000/ITER= 40000/" "$here/euler_axi.cfg.template" > "$d/euler.cfg"
  (cd "$d" && "$here/../../tools/su2/bin/SU2_CFD" euler.cfg > log.txt 2>&1 || true)
  tail -1 "$d/history.csv" | awk -F, -v m=$M -v f=$F '{print "ogive F", f, "M", m, "iter", $3, "rms", $4, "CD", $9}'
done
