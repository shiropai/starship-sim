#!/bin/zsh
# usage: meshes.sh WORKDIR PYTHON  builds the six phase-1 meshes and prints their SHA-256
H=${0:A:h}; W=$1; P=$2; mkdir -p $W
for d in m10:-10 p10:10; do $P $H/shape.py ${d#*:} $W/body_${d%:*}.geo
 for l in c:1 m:0.757576 f:0.573921; do n=${d%:*}${l%:*}; $P $H/domain.py $W/body_${d%:*}.geo ${l#*:} $W/$n.geo; gmsh -3 -nt 8 $W/$n.geo -o $W/$n.su2 -v 4 > $W/$n.log 2>&1; echo $n $(grep ^NELEM $W/$n.su2) $(grep -E "markers" $W/$n.log) $(grep -ciE "ill-shaped|^Error" $W/$n.log); done; done
( cd $W; shasum -a 256 *.su2 )
# area sensitivity (ruling 55, addition 2): leading edge moved in by .00395, coarse meshes m10ic and p10ic
# for d in m10i:-10 p10i:10; do $P $H/shape.py ${d#*:} $W/body_${d%:*}.geo 0.00395; $P $H/domain.py $W/body_${d%:*}.geo 1 $W/${d%:*}c.geo; gmsh -3 $W/${d%:*}c.geo -o $W/${d%:*}c.su2; done
