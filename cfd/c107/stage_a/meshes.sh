#!/bin/zsh
# usage: meshes.sh WORKDIR PYTHON   builds the meshes of stage A and prints element counts and SHA-256; nothing is solved here
H=${0:A:h}; W=$1; P=$2; mkdir -p $W
while read n wake factor scale side; do
 $P $H/mesh.py $W/$n.geo $wake $factor $scale ${=side}; gmsh -3 -nt 1 $W/$n.geo -o $W/$n.su2 -v 4 > $W/$n.log 2>&1
 echo $n $(grep ^NELEM $W/$n.su2) $(grep -o "markers.*" $W/$n.log) bad: $(grep -ciE "ill-shaped|^Error" $W/$n.log)
done <<L
near 3 1 1
near_s2 3 1 0.99
far 10 1 1
far_s2 10 1 0.99
cut 0 1 1
cut_s2 0 1 0.99
fine 3 0.5 1
fine_s2 3 0.5 0.99
wide 3 1 1 7.5
wide_s2 3 1 0.99 7.5
wide_fine 3 0.5 1 7.5
L
( cd $W; shasum -a 256 *.su2 )
