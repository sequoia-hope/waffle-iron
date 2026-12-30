#!/usr/bin/env bash
#
# build_occt_sidecar.sh — build the OCCT parity oracle (kernel 1.0 gate 1.4,
# docs/kernel_1_0.md §1; how to run it: docs/TESTING.md §"Running the OCCT
# parity oracle").
#
# Builds sidecars/occt/occt_boolean.cpp with plain g++ against the SYSTEM
# OpenCASCADE (no clone, no network) and places the binary and the two
# resource files it reads next to each other in
#
#     target/occt-sidecar/{occt_boolean, occt_boolean.tcl, DrawPlugin}
#
# which is where crates/test-harness/src/occt_sidecar.rs looks by default
# (override: OCCT_BOOLEAN_BIN). The build takes about a second and the
# script rebuilds every time, so an edited .tcl or .cpp is never stale.
#
# Requirements (Debian/Ubuntu names): g++, libocct-draw-dev,
# libocct-modeling-algorithms-7.9, libocct-data-exchange-7.9 — the runtime
# libraries plus the Draw Test Harness link libraries. See
# sidecars/occt/README.md for why the oracle goes through Draw.
#
# Tests that need the oracle print a SKIP line and pass when the binary is
# absent, so a machine without OCCT stays green.
set -euo pipefail

WORKSPACE="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SRC_DIR="${WORKSPACE}/sidecars/occt"
OUT_DIR="${OCCT_SIDECAR_OUT:-${WORKSPACE}/target/occt-sidecar}"
OCCT_LIB_DIR="${OCCT_LIB_DIR:-/usr/lib/x86_64-linux-gnu}"

log() { printf '[build_occt_sidecar] %s\n' "$*"; }

if ! command -v g++ >/dev/null 2>&1; then
  log "ERROR: g++ not found."
  exit 1
fi
for lib in TKDraw TKTopTest TKXSDRAW TKXSDRAWSTEP; do
  if [[ ! -e "${OCCT_LIB_DIR}/lib${lib}.so" ]]; then
    log "ERROR: ${OCCT_LIB_DIR}/lib${lib}.so not found."
    log "       Install OCCT's Draw development files (libocct-draw-dev) or set OCCT_LIB_DIR."
    exit 1
  fi
done

mkdir -p "${OUT_DIR}"
log "compiling ${SRC_DIR}/occt_boolean.cpp ..."
# TKDraw carries the three entry points the host calls; the Tcl script loads
# the modeling and STEP toolkits at run time (`pload`), so they are not
# link-time dependencies.
g++ -std=c++17 -O1 -Wall -Wextra -o "${OUT_DIR}/occt_boolean" \
  "${SRC_DIR}/occt_boolean.cpp" -L"${OCCT_LIB_DIR}" -lTKDraw
cp "${SRC_DIR}/occt_boolean.tcl" "${SRC_DIR}/DrawPlugin" "${OUT_DIR}/"

log "done: ${OUT_DIR}/occt_boolean"
log "  try: ${OUT_DIR}/occt_boolean union a.step b.step"
