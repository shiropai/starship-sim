#!/bin/zsh
# Builds SU2_CFD v8.6.0 twice: as published (SU2_CFD_plain) and with counter.patch (SU2_CFD_c107). usage: build.sh WORKDIR
# Called by run.py only, which holds the agreement of Nicholas and the clock. The official macOS program is x86_64, one core, no -march: the same here.
# SU2's own meson.py fetches meson, ninja and the header libraries it names by commit. Nothing is installed outside WORKDIR.
set -e
here=${0:A:h}; work=${1:A}; sha=75c06a9542a1b9c621acea9a60e1c37bead9ac84a19c9a3b3f4d899a958445c1
[[ -e $work/AGREED ]] || { echo 'no agreement yet: no file AGREED'; exit 1 }
cd $work
[[ -e su2.tgz ]] || curl -sfL -o su2.tgz https://codeload.github.com/su2code/SU2/tar.gz/refs/tags/v8.6.0
[[ $(shasum -a 256 su2.tgz | cut -d' ' -f1) == $sha ]] || { echo 'the source is not the one that was read'; exit 1 }
[[ -d SU2-8.6.0 ]] || tar xzf su2.tgz
cd SU2-8.6.0
export SSL_CERT_FILE=/etc/ssl/cert.pem    # the python3 here has no certificates of its own; the ones of macOS, still checked
export CC='clang -arch x86_64' CXX='clang++ -arch x86_64'
[[ -d build ]] || python3 meson.py setup build -Dwith-mpi=disabled -Dcpu-arch= -Denable-cgns=false -Denable-tecio=false
make_it() { nice -n 15 ./ninja -C build -j 4 SU2_CFD/src/SU2_CFD && cp build/SU2_CFD/src/SU2_CFD $work/$1; }
[[ -e $work/SU2_CFD_plain ]] || make_it SU2_CFD_plain
if [[ ! -e $work/SU2_CFD_c107 ]]; then
  grep -q C107_HOLD SU2_CFD/include/variables/CFlowVariable.hpp || patch -p1 < $here/counter.patch
  make_it SU2_CFD_c107
fi
shasum -a 256 $work/SU2_CFD_plain $work/SU2_CFD_c107
