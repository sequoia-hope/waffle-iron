#!/usr/bin/env bash
# Kernel 1.0 scoreboard (docs/kernel_1_0.md §2): prints each gate's computed
# numbers from the latest corpus report, the prospector seed reports and the
# faithfulness scoreboard. Items not yet measurable by a script say so.
#
#   ./scripts/kernel_1_0_score.sh [corpus_report.json]
#
# The corpus report defaults to target/assay_kv2_report.json (written by
# every full_corpus_categorized run).
set -euo pipefail
cd "$(dirname "$0")/.."

report="${1:-target/assay_kv2_report.json}"

echo "=== Kernel 1.0 scoreboard (docs/kernel_1_0.md) ==="
echo "commit: $(git rev-parse --short HEAD)"
echo

python3 - "$report" <<'PY'
import glob, json, os, re, sys

report = sys.argv[1]
print("Gate 1 — Correct / Gate 4 — Bounded (corpus)")
if os.path.exists(report):
    r = json.load(open(report))
    print(f"   corpus report: {report}")
    print(f"   {r['supported_correct']}C / {r['supported_wrong']}W / {r['error']}E / "
          f"{r['expected_error']}EE / {r['timeout']}T over {r['total']}")
    record_only = [c for c in r["cases"]
                   if re.search(r"exact_vs_mesh: .*bound_ratio ([0-9.e+-]+)", c.get("detail", ""))
                   and float(re.search(r"bound_ratio ([0-9.e+-]+)", c["detail"]).group(1)) > 1.0]
    mono = [c for c in r["cases"]
            if re.search(r"monotonicity: \d+ checked, \d+ not covered, ([1-9]\d*) violation", c.get("detail", ""))]
    print(f"   record-only O2 (exact_vs_mesh bound_ratio > 1): {len(record_only)} case(s)"
          + (": " + ", ".join(c['id'] for c in record_only) if record_only else ""))
    print(f"   record-only O5 (monotonicity violations): {len(mono)} case(s)"
          + (": " + ", ".join(c['id'] for c in mono) if mono else ""))
else:
    print(f"   no corpus report at {report}")

print()
print("Gate 1 / 3 / 4 — fresh prospector seeds (target/prospect/seed-N/report.jsonl)")
seeds = []
for path in glob.glob("target/prospect/seed-*/report.jsonl"):
    m = re.fullmatch(r"target/prospect/seed-(\d+)/report.jsonl", path)
    if m:
        seeds.append((int(m.group(1)), path))
for seed, path in sorted(seeds)[-3:]:
    cats = {}
    for line in open(path):
        line = line.strip()
        if line:
            c = json.loads(line)["category"]
            cats[c] = cats.get(c, 0) + 1
    n = sum(cats.values())
    w = sum(v for k, v in cats.items() if "WRONG" in k)
    e = cats.get("ERROR", 0)
    t = cats.get("TIMEOUT", 0)
    print(f"   seed {seed}: n={n}  WRONG {w}  ERROR {e} ({100.0*e/max(n,1):.1f} %)  TIMEOUT {t}  "
          + " ".join(f"{k}={v}" for k, v in sorted(cats.items())))
PY

echo
echo "Gate 2 — Faithful"
./scripts/faithfulness_score.sh | grep -E 'Debt \(|Not faithful \(' | sed 's/^ */   /'
echo "   consecutive clean independent audits: see docs/kernel_1_0.md §5 (manual)"
echo
echo "Gate 3 — Capable"
if [ -f target/pair-matrix/report.json ]; then
  python3 - target/pair-matrix/report.json "$(git rev-parse --short HEAD)" <<'PY'
import json, sys

r = json.load(open(sys.argv[1]))
head = sys.argv[2]
rep_commit = r.get("commit", "unstamped")
stale = "" if rep_commit == head else f" [STALE vs HEAD {head}]"
t = r["totals"]
vol_pairs = r.get("pairs_with_correct_volume_agreement")
vol_all = r.get("pairs_with_all_ops_correct_volume_agreement")
vol_clause = (
    f"; {vol_pairs}/{r['total_pairs']} CORRECT with volume agreement ({vol_all}/{r['total_pairs']} all 3 ops)"
    if vol_pairs is not None
    else ""
)
print(
    f"   surface-pair matrix ({sys.argv[1]}, commit {rep_commit}{stale}, {r['seeds_per_op']} seed(s)/op): "
    f"{r['pairs_with_correct_customer']}/{r['total_pairs']} pairs have a CORRECT customer "
    f"({r['pairs_with_all_ops_correct']}/{r['total_pairs']} all 3 ops{vol_clause}; "
    f"{r['buildable_pairs']} buildable, {r['not_buildable_pairs']} NOT BUILDABLE)"
)
ca = t.get("correct_volume_agree")
cnc = t.get("correct_volume_not_covered")
c_detail = f"{t['correct']}C({ca}A/{cnc}NC)" if ca is not None and cnc is not None else f"{t['correct']}C"
print(
    f"   runs: {c_detail} / {t['wrong']}W / {t['error']}E / "
    f"{t['timeout']}T / {t['unsupported']}U over {r['total_cases_run']}"
)
wrong_cases = [c["id"] for c in r.get("cases", []) if c.get("category") == "SUPPORTED_WRONG"]
if wrong_cases:
    print(f"   SUPPORTED_WRONG cases ({len(wrong_cases)}): {', '.join(wrong_cases)}")
missing = [
    row["pair"]
    for row in r.get("rows", [])
    if row.get("buildable") and not row.get("has_correct_customer")
]
if missing:
    print(f"   buildable pairs without a CORRECT customer ({len(missing)}): {', '.join(missing)}")
PY
elif ls crates/test-harness/tests/assay_pair_matrix*.rs >/dev/null 2>&1 || ls crates/test-harness/tests/surface_pair_matrix*.rs >/dev/null 2>&1; then
  echo "   surface-pair matrix test: present (no target/pair-matrix/report.json — run assay_pair_matrix)"
else
  echo "   surface-pair matrix test: not built (target 21/21)"
fi
echo
# Gate 3.7 (contact matrix), gate 3.2 (F5a) and gate 1.4 (OCCT oracle): each
# prints its report when one exists; until its harness is built it says so.
if [ -f target/contact-matrix/report.json ]; then
  python3 - target/contact-matrix/report.json <<'PY'
import json, sys

r = json.load(open(sys.argv[1]))
t = r["totals"]
print(f"   degenerate-contact matrix (assay_contact_matrix, commit {r['commit']}): "
      f"{r['cells_met']} of {r['admitted_cells']} admitted cells met, "
      f"{r['cells_with_findings']} with a finding, {r['cells_untested']} untested "
      f"(target: every admitted cell)")
print(f"   boolean runs {r['boolean_runs']}: {t['correct']} CORRECT / {t['refused_named']} refusal naming the class / "
      f"{t['wrong']} WRONG / {t['timeout']} TIMEOUT / {t['error_unnamed']} ERROR not naming it / "
      f"{t['unsupported_unnamed']} NotSupported not naming it / {t['blocked']} blocked by a setup step")
print(f"   {r['not_admitted_cells']} cells not admitted by their pair, {r['not_buildable_cells']} not buildable (B-spline)")
PY
elif [ -f crates/test-harness/tests/assay_contact_matrix.rs ]; then
  echo "   degenerate-contact matrix test: present (no target/contact-matrix/report.json — run assay_contact_matrix)"
else
  echo "   degenerate-contact matrix: not built (target: every cell CORRECT or typed)"
fi
if grep -rqE "^pub trait ParametricSurface" crates/yang-rs/src 2>/dev/null; then
  echo "   surface interface (F5a): trait present"
else
  echo "   surface interface (F5a): not built; $(grep -rE 'Surface::(Plane|Cylinder|Cone|Sphere|Torus)' crates/yang-rs/src --include='*.rs' | grep -v tests_unit | wc -l) surface-type matches in yang-rs"
fi
echo
echo "Gate 1.4 — independent kernel (OCCT)"
# A row that agrees neither as exported (AGREE) nor with its sampled curves
# refined (AGREE_REFINED) is owed a written adjudication (docs/kernel_1_0.md
# §1 gate 1.4). The report holds each against the checked-in table
# (crates/test-harness/corpora/occt_parity_adjudications.json): an entry
# counts only while both results of its row are still the shapes it
# recorded. The figure held against the target is the report's
# `adjudication.outstanding`: the rows not adjudicated PLUS the rows
# adjudicated as the kernel's own (KERNEL_WRONG, EXPORT) — a written verdict
# that the kernel is wrong is a known defect, not a pass. Everything printed
# here is the report's own block (`rejudge` or `summary` rewrites it).
if [ -f target/occt-parity/report.json ]; then
  python3 - target/occt-parity/report.json <<'PY'
import json, sys

r = json.load(open(sys.argv[1]))
t = r["totals"]
steps = sum(t.values())
refined = t.get("agree_refined", 0)
print(f"   OCCT parity (assay_occt_parity, commit {r['commit']}, OCCT {r['occt_version']}, "
      f"band {r['band']:g} relative): {t['agree']} of {steps} boolean steps AGREE, "
      f"{refined} more with their sampled curves refined (AGREE_REFINED)")
reruns = r.get("reruns") or []
if reruns:
    # Cases replayed since the run on a later kernel (`rerun_cases`): their
    # rows are that kernel's, every other row is the run's commit's.
    at = ", ".join(sorted({x["commit"] for x in reruns}))
    print(f"   {len(reruns)} case(s) replayed since on the kernel of {at}: "
          + "; ".join(f"{x['case']} {x['category']}, {len(x['rows_in_run'])} row(s) → {len(x['rows_now'])}"
                      for x in reruns))
print(f"   not agreeing, each owed a written verdict: {t['disagree']} DISAGREE / {t['occt_failed']} OCCT_FAILED / "
      f"{t['export_mismatch']} EXPORT_MISMATCH / {t['kernel_error']} KERNEL_ERROR")
a = r.get("adjudication")
if a is None or "outstanding" not in a:
    # A report written before the table, or before the figure, existed.
    print(f"   independent-kernel (OCCT) disagreements outstanding: {steps - t['agree'] - refined} "
          f"(the report carries no adjudication figure; run `summary` or `rejudge`) "
          f"(target: 0, over the corpus and two seeds)")
else:
    by = ", ".join(f"{n} {k}" for k, n in sorted(a["adjudicated"].items())) or "none"
    print(f"   independent-kernel (OCCT) disagreements outstanding: {a['outstanding']} of {a['rows']} "
          f"= {a['not_adjudicated']} not adjudicated ({len(a['unlisted'])} with no entry, "
          f"{len(a['open'])} OPEN, {len(a['stale'])} stale) + {len(a['kernel_wrong'])} KERNEL_WRONG "
          f"+ {len(a['export'])} EXPORT (target: 0, over the corpus and two seeds)")
    print(f"   adjudicated in writing (docs/occt_parity_adjudication.md): {by}")
    for name, what in (("kernel_wrong", "the kernel is wrong, to fix"),
                       ("export", "the kernel's STEP export is wrong, to fix"),
                       ("stale", "stale entry"), ("open", "OPEN"), ("unlisted", "no entry")):
        if a[name]:
            shown = ", ".join(a[name][:12]) + (" …" if len(a[name]) > 12 else "")
            print(f"   {what} ({len(a[name])}): {shown}")
    if a["obsolete"]:
        print(f"   table entries whose row now agrees (delete them): {', '.join(a['obsolete'])}")
c = r["coverage"]
print(f"   {c['disagree_rows_with_sampled_curves']} of the DISAGREE rows carry a sampled intersection curve "
      f"({c['rows_with_sampled_curves']} rows do); the kernel has no exact volume of its own for "
      f"{c['rows_without_kernel_result_volume']} results, no exact area for {c['rows_without_kernel_result_area']}")
# A difference in what the result IS, not in how much of it there is.
shape = ("bodies", "distinct surfaces per type", "the kernel's result is empty", "OCCT's result is empty")
deciding = lambda row: ((row["refined"]["findings"] + row["refined"].get("withheld", []))
                        if row.get("refined") else row["findings"])
shape_rows = [row["case_id"] for row in r["rows"] if row["verdict"] == "DISAGREE"
              and any(f["kind"] == "disagreement" and f["text"].startswith(shape) for f in deciding(row))]
shape_cases = sorted(set(shape_rows))
print(f"   DISAGREE rows that differ in body count or surface census: {len(shape_rows)}"
      + (f" (cases: {', '.join(shape_cases[:20])}{' …' if len(shape_cases) > 20 else ''})" if shape_cases else ""))
for s in r["suites"]:
    c = s["counts"]
    print(f"   suite {s['name']}: {s['correct_cases']} CORRECT of {s['cases']} cases "
          f"({s['correct_cases_without_boolean']} without a boolean), "
          f"{c['agree'] + c.get('agree_refined', 0)} of {sum(c.values())} steps agree — {s['source']}")
open_cases = sorted({row["case_id"] for row in r["rows"] if row["verdict"] not in ("AGREE", "AGREE_REFINED")})
if open_cases:
    shown = ", ".join(open_cases[:40]) + (" …" if len(open_cases) > 40 else "")
    print(f"   cases with a row that does not agree ({len(open_cases)}): {shown}")
PY
elif [ -f crates/test-harness/tests/assay_occt_parity.rs ]; then
  echo "   OCCT parity test: present (no target/occt-parity/report.json — build the sidecar with"
  echo "   scripts/build_occt_sidecar.sh, then run assay_occt_parity; target: 0 unadjudicated disagreements)"
else
  echo "   oracle not built (target: 0 unadjudicated disagreements)"
fi
echo
echo "Gate 4 — panics (K7)"
echo "   not yet gated: K7 lands clippy::expect_used/unwrap_used deny in yang-rs"
echo "   (the 2026-10-28 review counted ~60 production sites)"
