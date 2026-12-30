#!/usr/bin/env bash
# Run one of this directory's Draw scripts on a boolean step's STEP files,
# inside the OCCT parity sidecar's host (dev-only; OCCT is a black box here,
# as in ../occt_boolean.tcl). Evidence for docs/occt_parity_adjudication.md.
#
#   sidecars/occt/adjudication/run.sh <script.tcl> <union|cut|intersect> <a.step> <b.step> <ours.step>
#
# The script reads its inputs from OCCT_BOOLEAN_OP / _A / _B / _OURS and any
# ADJ_* variable of its own, and writes to $::out. The sidecar binary is
# target/occt-sidecar/occt_boolean (scripts/build_occt_sidecar.sh), or
# $OCCT_BOOLEAN_BIN.
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "${here}/../../.." && pwd)"
bin="${OCCT_BOOLEAN_BIN:-${root}/target/occt-sidecar/occt_boolean}"
[ -x "${bin}" ] || { echo "no sidecar at ${bin}: run scripts/build_occt_sidecar.sh" >&2; exit 2; }
[ $# -eq 5 ] || { sed -n '2,12p' "${BASH_SOURCE[0]}" >&2; exit 2; }
script="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
# The host runs `occt_boolean.tcl` of its resource directory: hand it one
# that loads the same toolkits and sources the script asked for.
res="$(mktemp -d)"
trap 'rm -rf "${res}"' EXIT
cp "${here}/../DrawPlugin" "${res}/"
cat > "${res}/occt_boolean.tcl" <<'TCL'
pload -DrawPlugin MODELING XSDRAW STEP
proc g {args} { uplevel #0 $args }
set ::out [open "/dev/fd/$::env(OCCT_BOOLEAN_OUT_FD)" w]
if {[catch {source $::env(ADJ_SCRIPT)} msg]} { puts $::out "SCRIPT ERROR: $msg\n$::errorInfo" }
close $::out
exit 0
TCL
ADJ_SCRIPT="${script}" OCCT_BOOLEAN_RESOURCES="${res}" "${bin}" "$2" "$3" "$4" --ours "$5" 2>/dev/null
