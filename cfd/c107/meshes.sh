#!/bin/zsh
# usage: meshes.sh WORKDIR PYTHON [LETTERS]  builds the meshes for each letter (default: c i m f) and prints their SHA-256
# c, m, f = coarse, medium, fine; i = area sensitivity (ruling 55, addition 2): leading edge moved in by .00395, coarse, m10ic and p10ic
H=${0:A:h}; W=$1; P=$2; mkdir -p $W; typeset -A F=(c 1 m 0.757576 f 0.573921 i 1)
for l in ${=3:-c i m f}; do for d in m10:-10 p10:10; do b=${d%:*}; n=$b$l; inset=(); [ $l = i ] && { b=${b}i; n=${b}c; inset=(0.00395); }
 $P $H/shape.py ${d#*:} $W/body_$b.geo $inset; $P $H/domain.py $W/body_$b.geo $F[$l] $W/$n.geo; gmsh -3 -nt 8 $W/$n.geo -o $W/$n.su2 -v 4 > $W/$n.log 2>&1
 echo $n $(grep ^NELEM $W/$n.su2) $(grep -E "markers" $W/$n.log) $(grep -ciE "ill-shaped|^Error" $W/$n.log); done; done
( cd $W; shasum -a 256 *.su2 )
