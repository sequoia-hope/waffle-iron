//! Kernel 1.0 gate 1.4 — the independent-kernel (OCCT) parity oracle
//! (`docs/kernel_1_0.md` §1 "Gate 1 — Correct" item 4; how to run it:
//! `docs/TESTING.md` §"Running the OCCT parity oracle").
//!
//! Every boolean a case asks the kernel for is recorded on the SAME replay
//! that earns the case its category
//! (`test_harness::recording_kernel::RecordingKernel` under
//! `assay::categorize`). For each case categorized CORRECT, each recorded
//! boolean — both operands exported as STEP — is then run through
//! OpenCASCADE as a black box (`sidecars/occt/`,
//! `test_harness::occt_sidecar`) and judged against the kernel's result
//! (`assay::occt_parity::judge`): AGREE / DISAGREE / OCCT_FAILED /
//! EXPORT_MISMATCH. A row that does not agree and carries a sampled
//! intersection curve is read a second time with its curves refined
//! (`assay::step_refine`): AGREE_REFINED when nothing differs there, no
//! as-exported finding was a difference of shape, and every sampled curve
//! lies in the regime the refinement was measured in. A row that still does
//! not agree is a finding to adjudicate in writing: the report holds them
//! against the checked-in table
//! (`crates/test-harness/corpora/occt_parity_adjudications.json`, evidence
//! in `docs/occt_parity_adjudication.md`) and counts the rows outstanding —
//! not adjudicated, or adjudicated as the kernel's own. This test reports;
//! it never fails on a row.
//!
//! Suites, in order: the surface-pair matrix's booleans (`pair-matrix`, the
//! gate 3.1 generator), then every boolean step of every corpus case
//! (`corpus`).
//!
//! Full run (`#[ignore]`):
//!   `ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900 cargo test --release -p test-harness --test assay_occt_parity occt_parity -- --ignored --exact --nocapture`
//! writes `target/occt-parity/report.json` and prints `OCCT_PARITY …` lines.
//!
//! One case, in full (`#[ignore]`; also the subprocess worker):
//!   `ASSAY_CASE=R0001 cargo test --release -p test-harness --test assay_occt_parity single_case -- --ignored --exact --nocapture`
//!
//! Environment:
//! - `OCCT_PARITY_SUITES` — comma list of `pair-matrix`, `corpus`, `seeds`
//!   (default all three; `seeds` is empty without `OCCT_PARITY_SEED_DIRS`).
//! - `OCCT_PARITY_DIR` — the corpus suite's directory (default
//!   `app/tests/cases/assay`).
//! - `OCCT_PARITY_SEED_DIRS` — comma list of prospector seed directories
//!   (`target/prospect/seed-6`, or its `candidates/`); each is a suite named
//!   after the seed directory.
//! - `OCCT_PARITY_OUT` — report path (default `target/occt-parity/report.json`).
//! - `OCCT_PARITY_KEEP=1` — keep the STEP files of AGREE rows too.
//! - `OCCT_PARITY_CASES` — comma list of case ids for `rerun_cases`.
//! - `OCCT_PARITY_OCCT_TIMEOUT_SECS` — wall limit of one OCCT run (default 600).
//! - `OCCT_PARITY_ADJUDICATIONS` — the adjudication table (default the
//!   checked-in one).
//! - `OCCT_PARITY_REFINE_DENSITY` — cubic pieces per exported chord in the
//!   refined reading (default 4).
//! - `PAIR_MATRIX_SEEDS`, `ASSAY_JOBS`, `ASSAY_CASE_TIMEOUT_SECS` — as in
//!   `assay_pair_matrix` and `assay_kv2`.
//!
//! `rejudge` judges an existing report again — the verdicts from the OCCT
//! reports it holds, the refined reading from the STEP files still on disk,
//! the adjudication table as it stands — without replaying a case;
//! `evidence` runs the evidence again on its rows that do not agree;
//! `summary` prints its summary and applies the table as it is now (the
//! report's adjudication block is rewritten); `adjudication_entries` prints
//! a table entry for each of its rows that has none.
//!
//! `rerun_cases` measures a kernel fix against a finished run: it replays
//! the cases named in `OCCT_PARITY_CASES` on the kernel of this checkout
//! and puts their rows in the report in place of the ones it holds:
//!   `OCCT_PARITY_CASES=X00000006-00121 OCCT_PARITY_SEED_DIRS=target/prospect/seed-6 cargo test --release -p test-harness --test assay_occt_parity rerun_cases -- --ignored --exact --nocapture`
//! The report names each such case with its commit (`reruns`); every other
//! row stays the run's. A case that is no longer CORRECT has no row.
//!
//! Without the sidecar binary every test prints a `SKIP` line and passes.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use test_harness::assay::categorize::{categorize_in, CaseOutcome, Category};
use test_harness::assay::cpu_runner::{
    default_assay_jobs, emit_assay_outcome_with_extra, run_batch_with_extra,
    run_with_cpu_timeout_map, RunProvenance,
};
use test_harness::assay::gen::AssayMeta;
use test_harness::assay::occt_parity::{
    adjudicate, distributions, document_hash, finding_signatures, judge, refine_step_files,
    refined_path, write_steps, AdjudicatedAs, Adjudication, AdjudicationSummary, AdjudicationTable,
    CaseReplay, Coverage, Evidence, Fingerprint, KernelResult, ParityReport, ParityRow,
    RecordedStep, SuiteSummary, Verdict, VerdictCounts, CORRECT, REL_BAND,
};
use test_harness::assay::pair_matrix::{
    build_pair_case, parse_case_id, resolve_git_commit, MatrixOp, ALL_SURFACE_PAIRS,
};
use test_harness::assay::randomized_runner::{discover_cases, DiscoveredCase};
use test_harness::assay::step_refine::MAX_SAGITTA_OVER_CHORD;
use test_harness::occt_sidecar::{occt_boolean_bin, run_occt_boolean};
use test_harness::recording_kernel::RecordingKernel;
use test_harness::ModelBuilder;

const DEFAULT_CASE_TIMEOUT_SECS: u64 = 900;
const DEFAULT_OCCT_TIMEOUT_SECS: u64 = 600;
/// Cubic pieces per exported chord in the refined reading. A cubic's error
/// falls with the fourth power of its length, so 4 leaves 1/256 of what 1
/// does; `docs/occt_parity_adjudication.md` holds what the run measures at
/// 2, 4 and 8 (one row is not yet inside the band at 2; no verdict moves
/// from 4 to 8).
const DEFAULT_REFINE_DENSITY: u64 = 4;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn out_dir() -> PathBuf {
    workspace_root().join("target/occt-parity")
}

fn report_path() -> PathBuf {
    std::env::var_os("OCCT_PARITY_OUT")
        .map(PathBuf::from)
        .unwrap_or_else(|| out_dir().join("report.json"))
}

fn corpus_dir() -> PathBuf {
    std::env::var_os("OCCT_PARITY_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| workspace_root().join("app/tests/cases/assay"))
}

/// The prospector seeds to run, as `(suite name, candidates directory)`.
fn seed_dirs() -> Vec<(String, PathBuf)> {
    let Ok(list) = std::env::var("OCCT_PARITY_SEED_DIRS") else {
        return Vec::new();
    };
    list.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| {
            let given = PathBuf::from(s);
            let (seed, candidates) = if given.join("candidates").is_dir() {
                (given.clone(), given.join("candidates"))
            } else {
                (
                    given.parent().map(Path::to_path_buf).unwrap_or_default(),
                    given.clone(),
                )
            };
            assert!(
                candidates.is_dir(),
                "OCCT_PARITY_SEED_DIRS: {} is not a directory",
                candidates.display()
            );
            let name = seed
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| panic!("OCCT_PARITY_SEED_DIRS: {s:?} names no seed"));
            (name, candidates)
        })
        .collect()
}

fn adjudications_path() -> PathBuf {
    std::env::var_os("OCCT_PARITY_ADJUDICATIONS")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpora/occt_parity_adjudications.json")
        })
}

/// The adjudication table. A table that cannot be read is a broken
/// checkout, not an empty table.
fn adjudication_table() -> AdjudicationTable {
    let path = adjudications_path();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"));
    AdjudicationTable::parse(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"))
}

fn env_secs(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

/// Where a case's STEP files go. Case ids are file stems, never paths.
fn case_work_dir(id: &str) -> PathBuf {
    out_dir().join("work").join(id)
}

/// The corpus suite's cases: the directory's manifest when it has one (the
/// corpus), else every `<id>.waffle` with its `<id>.meta.json` (a prospector
/// seed's candidates).
fn corpus_cases(dir: &Path) -> Vec<DiscoveredCase> {
    if dir.join("manifest.json").exists() {
        return discover_cases(dir);
    }
    let mut cases: Vec<DiscoveredCase> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "waffle"))
                .filter_map(|p| {
                    let id = p.file_stem()?.to_string_lossy().to_string();
                    let meta_path = p.with_file_name(format!("{id}.meta.json"));
                    meta_path.exists().then_some(DiscoveredCase {
                        id,
                        waffle_path: p,
                        meta_path,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    cases.sort_by(|a, b| a.id.cmp(&b.id));
    cases
}

/// A case's document and meta: a pair-matrix id is generated, anything else
/// is read from the corpus suite's directory or, failing that, a seed's.
fn load_case(id: &str) -> Result<(String, AssayMeta), String> {
    if let Some((pair, op, seed)) = parse_case_id(id) {
        let g = build_pair_case(pair, op, seed).map_err(|e| format!("generator failed: {e}"))?;
        return Ok((g.waffle_json, g.meta));
    }
    let dirs: Vec<PathBuf> = std::iter::once(corpus_dir())
        .chain(seed_dirs().into_iter().map(|(_, d)| d))
        .collect();
    let case = dirs
        .iter()
        .find_map(|dir| corpus_cases(dir).into_iter().find(|c| c.id == id))
        .ok_or_else(|| format!("case {id} not in {dirs:?}"))?;
    let waffle =
        fs::read_to_string(&case.waffle_path).map_err(|e| format!("cannot read .waffle: {e}"))?;
    let meta = fs::read_to_string(&case.meta_path)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
        .map_err(|e| format!("cannot read .meta.json: {e}"))?;
    Ok((waffle, meta))
}

/// What a case's replay hands the driver besides its category.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct CaseRecording {
    /// Every boolean the kernel was asked for, in order. Its STEP files are
    /// on disk only when the case is CORRECT.
    steps: Vec<RecordedStep>,
    /// Booleans recorded (also for a case that is not CORRECT).
    booleans: usize,
    /// Wall time the recording added to the replay.
    capture_secs: f64,
    /// Why this replay says nothing of the kernel: the case did not load,
    /// its STEP files could not be written, it was cut off at its budget.
    /// The outcome is then `ERROR` or `TIMEOUT` like a case the kernel
    /// refuses, and only this tells the two apart.
    #[serde(default)]
    failure: Option<String>,
    /// `document_hash` of the document that was replayed.
    #[serde(default)]
    document: Option<String>,
}

/// Categorize `id` on the recording kernel — one replay gives both the
/// category and the operands of every boolean it ran.
fn evaluate_case(id: &str) -> (CaseOutcome, CaseRecording) {
    let fail = |detail: String, document: Option<String>| {
        (
            CaseOutcome {
                id: id.to_string(),
                category: Category::Error,
                detail: detail.clone(),
            },
            CaseRecording {
                failure: Some(detail),
                document,
                ..CaseRecording::default()
            },
        )
    };
    let (waffle_json, meta) = match load_case(id) {
        Ok(c) => c,
        Err(e) => return fail(e, None),
    };
    let document = Some(document_hash(&waffle_json));
    let (kernel, log) = RecordingKernel::kernel_v2();
    let (outcome, _builder) = categorize_in(
        id,
        &waffle_json,
        &meta,
        ModelBuilder::with_kernel(Box::new(kernel)),
    );
    let calls = log.lock().map(|l| l.clone()).unwrap_or_default();
    let mut rec = CaseRecording {
        steps: Vec::new(),
        booleans: calls.len(),
        capture_secs: calls.iter().map(|c| c.capture_secs).sum(),
        failure: None,
        document: document.clone(),
    };
    if outcome.category == Category::SupportedCorrect {
        let dir = case_work_dir(id);
        // A previous run's files must not be mistaken for this one's.
        let _ = fs::remove_dir_all(&dir);
        let doc: Option<Value> = serde_json::from_str(&waffle_json).ok();
        match write_steps(&calls, &dir, doc.as_ref()) {
            Ok(steps) => rec.steps = steps,
            Err(e) => {
                return fail(
                    format!("cannot write the STEP files under {}: {e}", dir.display()),
                    document,
                )
            }
        }
    }
    (outcome, rec)
}

fn evaluate_case_with_timeout(id: &str, budget: Duration) -> (CaseOutcome, CaseRecording) {
    let owned = id.to_string();
    run_with_cpu_timeout_map(
        id,
        budget,
        move || evaluate_case(&owned),
        |o| {
            let failure = Some(format!("cut off at its budget: {}", o.detail));
            (
                o,
                CaseRecording {
                    failure,
                    ..CaseRecording::default()
                },
            )
        },
    )
}

/// Run OCCT on one recorded step and judge it.
fn judge_step(
    bin: &Path,
    suite: &str,
    case_id: &str,
    step: RecordedStep,
    timeout: Duration,
) -> ParityRow {
    let t0 = Instant::now();
    let occt = match (&step.a_step, &step.b_step) {
        (Some(a), Some(b)) => run_occt_boolean(
            bin,
            step.op,
            a,
            b,
            step.result_step.as_deref(),
            false,
            timeout,
        )
        .map_err(|e| e.to_string()),
        // The kernel refused an operand's export: `judge` reports it from
        // `export_errors`; there is nothing to hand OCCT.
        _ => Err("an operand has no STEP file".to_string()),
    };
    let occt_secs = t0.elapsed().as_secs_f64();
    let j = judge(&step, &occt, REL_BAND);
    let (occt, occt_error) = match occt {
        Ok(r) => (Some(r), None),
        Err(e) => (None, Some(e)),
    };
    let mut row = ParityRow {
        suite: suite.to_string(),
        case_id: case_id.to_string(),
        verdict: j.verdict,
        findings: j.findings,
        diffs: j.diffs,
        recorded: step,
        occt,
        occt_error,
        occt_secs,
        evidence: None,
        evidence_note: None,
        refined: None,
        refined_note: None,
    };
    attach_refined(bin, &mut row, timeout);
    attach_evidence(bin, &mut row, timeout);
    row
}

/// For a row that did not agree as exported and carries a sampled curve:
/// rewrite the sampled curves of its files (`assay::step_refine`), run OCCT
/// on the rewritten files and judge that run. The row takes the verdict
/// that second reading gives it (`RefinedReading::row_verdict`).
/// `row.verdict` must be the as-exported one.
fn attach_refined(bin: &Path, row: &mut ParityRow, timeout: Duration) {
    row.refined = None;
    row.refined_note = None;
    if !row.wants_refined() {
        return;
    }
    let density = env_secs("OCCT_PARITY_REFINE_DENSITY", DEFAULT_REFINE_DENSITY).max(1) as usize;
    let files = match refine_step_files(&row.recorded, density) {
        Ok(f) => f,
        Err(e) => {
            row.refined_note = Some(e);
            return;
        }
    };
    let t0 = Instant::now();
    let occt = run_occt_boolean(
        bin,
        row.recorded.op,
        &files.a,
        &files.b,
        files.ours.as_deref(),
        false,
        timeout,
    )
    .map_err(|e| e.to_string());
    row.set_refined(density, files.stats, occt, t0.elapsed().as_secs_f64());
}

/// For a row that is not AGREE: a second OCCT run that also holds the two
/// results against each other point by point and estimates the operands'
/// overlap by point classification. Evidence for the reader; the verdict
/// stands.
fn attach_evidence(bin: &Path, row: &mut ParityRow, timeout: Duration) {
    if row.verdict.agrees() {
        return;
    }
    let s = &row.recorded;
    let (Some(a), Some(b)) = (&s.a_step, &s.b_step) else {
        row.evidence_note = Some("an operand has no STEP file".to_string());
        return;
    };
    let ours = s.result_step.as_deref();
    if !(a.exists() && b.exists() && ours.is_none_or(Path::exists)) {
        row.evidence_note = Some("the row's STEP files are gone".to_string());
        return;
    }
    match run_occt_boolean(bin, s.op, a, b, ours, true, timeout) {
        Ok(r) => {
            row.evidence = Some(Evidence::of(s, &r));
            row.evidence_note = None;
        }
        Err(e) => row.evidence_note = Some(e.to_string()),
    }
}

fn remove_step_files(step: &RecordedStep) {
    for p in [&step.a_step, &step.b_step, &step.result_step]
        .into_iter()
        .flatten()
    {
        let _ = fs::remove_file(p);
        let _ = fs::remove_file(refined_path(p));
    }
}

fn opt_e4(x: Option<f64>) -> String {
    x.map_or_else(|| "—".to_string(), |v| format!("{v:.4e} m³"))
}

fn opt_e(x: Option<f64>) -> String {
    x.map_or_else(|| "—".to_string(), |v| format!("{v:.3e}"))
}

/// Everything needed to adjudicate one row, as text.
/// |ΔV| / A: the result volume difference (the kernel's exact volume, or
/// OCCT's reading of the kernel's result where there is none, against OCCT's
/// result) as the thickness of a uniform layer over OCCT's result. A length
/// to hold against a tolerance or a chord error when reading a row; no
/// verdict uses it.
fn volume_difference_as_a_layer(r: &ParityRow) -> Option<f64> {
    let occt = r.occt.as_ref()?;
    let res = occt.result.as_ref()?;
    let (v, a) = (res.volume?, res.area?);
    let ours = match &r.recorded.result {
        KernelResult::Solids { measures } => measures.volume,
        _ => None,
    }
    .or_else(|| occt.ours.as_ref()?.measures.as_ref()?.volume)?;
    (a > 0.0).then(|| (ours - v).abs() / a)
}

fn row_text(r: &ParityRow) -> String {
    use std::fmt::Write as _;
    let s = &r.recorded;
    let mut t = String::new();
    let _ = writeln!(
        t,
        "{} {} step {} {} [{}] feature {} {:?}",
        r.verdict.label(),
        r.case_id,
        s.step,
        s.op.arg(),
        r.suite,
        s.feature_index
            .map_or_else(|| "?".to_string(), |i| i.to_string()),
        s.feature_name.as_deref().unwrap_or("?"),
    );
    for f in &r.findings {
        let _ = writeln!(t, "    {:?}: {}", f.kind, f.text);
    }
    let _ = writeln!(
        t,
        "    relative differences: result volume {} area {} | same integrator: volume {} area {}",
        opt_e(r.diffs.result_volume),
        opt_e(r.diffs.result_area),
        opt_e(r.diffs.result_volume_as_read),
        opt_e(r.diffs.result_area_as_read),
    );
    let _ = writeln!(
        t,
        "    export (kernel vs OCCT as read) volume a {} b {} result {} | sampled curves a/b/result {:?}",
        opt_e(r.diffs.export_volume[0]),
        opt_e(r.diffs.export_volume[1]),
        opt_e(r.diffs.export_volume[2]),
        s.sampled_curves,
    );
    if let Some(x) = &r.refined {
        let _ = writeln!(
            t,
            "    as exported the row was {}; the lines above are that reading. With the sampled \
             curves refined ({} cubic piece(s) per chord) it is {}:",
            x.raw_verdict.label(),
            x.density,
            x.verdict.label(),
        );
        for f in &x.findings {
            let _ = writeln!(t, "      {:?}: {}", f.kind, f.text);
        }
        if !x.withheld.is_empty() {
            let _ = writeln!(
                t,
                "      what a refined reading cannot answer, so the row is not AGREE_REFINED \
                 whatever it finds (as exported, or about the refinement itself):"
            );
            for f in &x.withheld {
                let _ = writeln!(t, "        {:?}: {}", f.kind, f.text);
            }
        }
        let _ = writeln!(
            t,
            "      relative differences: result volume {} area {} | same integrator: volume {} area {}",
            opt_e(x.diffs.result_volume),
            opt_e(x.diffs.result_area),
            opt_e(x.diffs.result_volume_as_read),
            opt_e(x.diffs.result_area_as_read),
        );
        let _ = writeln!(
            t,
            "      measured sampling error (as exported vs refined): kernel's result as read \
             volume {} area {} | OCCT's result volume {} area {}",
            opt_e(x.sampling.kernel_result_volume),
            opt_e(x.sampling.kernel_result_area),
            opt_e(x.sampling.occt_result_volume),
            opt_e(x.sampling.occt_result_area),
        );
        for (name, st) in ["a", "b", "result"].iter().zip(&x.stats) {
            let Some(st) = st.filter(|st| st.curves > 0) else {
                continue;
            };
            let _ = writeln!(
                t,
                "      {name}: {} sampled curve(s), {} chord(s), {:.4e} mm; largest sagitta \
                 {:.3e} mm, {:.4} of its chord at most, Σ sagitta × chord {:.3e} mm²; refined {} \
                 (sagitta {:.3e} mm, Σ {:.3e} mm²), off-surface {}, left {}, beyond the measured \
                 regime {}, turning back {}; largest sample residual {:.1e} mm",
                st.curves,
                st.chords,
                st.length,
                st.max_sagitta,
                st.max_sagitta_over_chord,
                st.sagitta_area,
                st.refined,
                st.max_sagitta_refined,
                st.sagitta_area_refined,
                st.off_surface,
                st.unrefined,
                st.coarse,
                st.doubled_back,
                st.max_residual,
            );
        }
        if let Some(e) = &x.occt_error {
            let _ = writeln!(t, "      OCCT: {e}");
        }
    }
    if let Some(n) = &r.refined_note {
        let _ = writeln!(t, "    refined reading: none ({n})");
    }
    if let Some(layer) = volume_difference_as_a_layer(r) {
        let _ = writeln!(
            t,
            "    the volume difference spread over OCCT's result area is a layer {layer:.3e} m thick"
        );
    }
    if let Some(e) = &r.occt_error {
        let _ = writeln!(t, "    OCCT: {e}");
    }
    if let Some(d) = r.evidence.and_then(|e| e.vertex_distance) {
        let side = |d: &test_harness::occt_sidecar::VertexDistance| {
            format!(
                "{} over {} vertices{}",
                d.max
                    .map_or_else(|| "—".to_string(), |x| format!("{x:.3e} m")),
                d.vertices,
                if d.unmeasured > 0 {
                    format!(" ({} unmeasured)", d.unmeasured)
                } else {
                    String::new()
                }
            )
        };
        let _ = writeln!(
            t,
            "    evidence, largest vertex-to-boundary distance: kernel → OCCT {} | OCCT → kernel as read {}",
            side(&d.ours_to_result),
            side(&d.result_to_ours)
        );
    }
    if let Some(o) = r.evidence.and_then(|e| e.overlap) {
        let l = &o.lattice;
        let _ = writeln!(
            t,
            "    evidence, V(A ∩ B): OCCT's point classifier on a {}-point lattice {:.4e} m³ \
             ({} in both, {} on a boundary, {} unclassified) | implied by the kernel's result {} | \
             implied by OCCT's result {}",
            l.points,
            l.volume,
            l.both,
            l.on,
            l.failed,
            opt_e4(o.implied_by_kernel),
            opt_e4(o.implied_by_occt),
        );
    }
    if let Some(n) = &r.evidence_note {
        let _ = writeln!(t, "    evidence: none ({n})");
    }
    let files: Vec<String> = [&s.a_step, &s.b_step, &s.result_step]
        .into_iter()
        .flatten()
        .map(|p| p.display().to_string())
        .collect();
    if !files.is_empty() {
        let _ = writeln!(t, "    files: {}", files.join(" "));
    }
    t
}

// ── One case (manual diagnosis, and the driver's subprocess worker) ─────────

/// A case that cannot be loaded comes back `ERROR`, as a case the kernel
/// refuses does; the recording says it is a failed replay, which is what
/// keeps `rerun_cases` from deleting the case's rows for it.
#[test]
fn a_case_that_does_not_load_is_a_failed_replay_not_a_kernel_error() {
    let id = "no_such_case_of_any_suite";
    let (outcome, rec) = evaluate_case(id);
    assert_eq!(outcome.category, Category::Error);
    let why = rec.failure.expect("a case that did not load is a failure");
    assert!(why.starts_with(&format!("case {id} not in ")), "{why}");
    assert!(rec.steps.is_empty() && rec.document.is_none());
    // It crosses the worker protocol with its failure.
    let back: CaseRecording = serde_json::from_value(
        serde_json::to_value(&CaseRecording {
            failure: Some(why.clone()),
            ..CaseRecording::default()
        })
        .unwrap(),
    )
    .unwrap();
    assert_eq!(back.failure, Some(why));
    // A recording written before the field existed is not a failure.
    let old: CaseRecording =
        serde_json::from_str(r#"{"steps":[],"booleans":2,"capture_secs":0.0}"#).unwrap();
    assert!(old.failure.is_none() && old.booleans == 2);
}

/// `ASSAY_CASE=<id>`: replay one case on the recording kernel and emit its
/// outcome with the recorded steps (the driver's worker protocol). Run by
/// hand — the driver marks its workers with `OCCT_PARITY_WORKER` — it also
/// runs OCCT on every step and prints each row in full.
#[test]
#[ignore]
fn single_case() {
    let Ok(id) = std::env::var("ASSAY_CASE") else {
        println!("single_case: ASSAY_CASE not set — nothing to do (manual/driver runner)");
        return;
    };
    let budget = Duration::from_secs(env_secs(
        "ASSAY_CASE_TIMEOUT_SECS",
        DEFAULT_CASE_TIMEOUT_SECS,
    ));
    let t0 = Instant::now();
    let (outcome, rec) = evaluate_case_with_timeout(&id, budget);
    println!(
        "{id}: {} ({:.1}s, {} boolean(s), recording {:.2}s) — {}",
        outcome.category.label(),
        t0.elapsed().as_secs_f64(),
        rec.booleans,
        rec.capture_secs,
        outcome.detail
    );
    if std::env::var_os("OCCT_PARITY_WORKER").is_none() {
        if let Some(bin) = occt_boolean_bin() {
            if outcome.category != Category::SupportedCorrect {
                println!("{id}: not CORRECT — its booleans are not compared");
            }
            let timeout = Duration::from_secs(env_secs(
                "OCCT_PARITY_OCCT_TIMEOUT_SECS",
                DEFAULT_OCCT_TIMEOUT_SECS,
            ));
            let rows: Vec<ParityRow> = rec
                .steps
                .iter()
                .cloned()
                .map(|s| judge_step(&bin, "single", &id, s, timeout))
                .collect();
            for r in &rows {
                print!("{}", row_text(r));
            }
            println!("OCCT_PARITY {id}: {}", VerdictCounts::of(&rows).line());
            let path = out_dir().join("single").join(format!("{id}.json"));
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            match fs::write(&path, serde_json::to_string_pretty(&rows).unwrap()) {
                Ok(()) => println!("rows written to {}", path.display()),
                Err(e) => println!("cannot write {}: {e}", path.display()),
            }
        }
    }
    let extra = serde_json::to_value(&rec).expect("serialize CaseRecording");
    emit_assay_outcome_with_extra(&outcome, Some(&extra));
}

// ── Evidence for an existing report ─────────────────────────────────────────

/// Run the evidence again on every row of an existing report that is not
/// AGREE (after a sidecar change, say). Their STEP files are still on disk;
/// no kernel replay, no verdict changes. The report is rewritten in place
/// and the summary printed again.
#[test]
#[ignore = "kernel 1.0 gate 1.4 measurement — needs the OCCT sidecar and an existing report"]
fn evidence() {
    let Some(bin) = occt_boolean_bin() else {
        return;
    };
    let path = report_path();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"));
    let mut report: ParityReport =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?} is not a report: {e}"));
    let timeout = Duration::from_secs(env_secs(
        "OCCT_PARITY_OCCT_TIMEOUT_SECS",
        DEFAULT_OCCT_TIMEOUT_SECS,
    ));
    let todo: Vec<usize> = (0..report.rows.len())
        .filter(|&i| !report.rows[i].verdict.agrees())
        .collect();
    let rows = &report.rows;
    let done = parallel_map(&todo, default_assay_jobs(), |&i| {
        let mut row = rows[i].clone();
        attach_evidence(&bin, &mut row, timeout);
        row
    });
    let mut attached = 0usize;
    for (i, row) in todo.iter().zip(done) {
        attached += usize::from(row.evidence.is_some());
        report.rows[*i] = row;
    }
    print_summary(&report.rows, &report.occt_version);
    fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
        .unwrap_or_else(|e| panic!("cannot write {path:?}: {e}"));
    println!(
        "OCCT_PARITY evidence: {attached} of {} rows that do not agree now carry evidence ({})",
        report.totals.open(),
        path.display()
    );
}

fn read_report() -> (PathBuf, ParityReport) {
    let path = report_path();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"));
    let report =
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path:?} is not a report: {e}"));
    (path, report)
}

/// Judge an existing report again, without replaying a case: every row's
/// as-exported verdict from the OCCT report the row holds, the refined
/// reading of the rows that then do not agree and carry a sampled curve
/// (their STEP files are still on disk; one OCCT run each), and the
/// adjudication table as it stands. The report is rewritten in place. This
/// is how a change to the judgement, to the refinement or to the table is
/// measured against a finished run.
#[test]
#[ignore = "kernel 1.0 gate 1.4 measurement — needs the OCCT sidecar and an existing report"]
fn rejudge() {
    let Some(bin) = occt_boolean_bin() else {
        return;
    };
    let (path, mut report) = read_report();
    let timeout = Duration::from_secs(env_secs(
        "OCCT_PARITY_OCCT_TIMEOUT_SECS",
        DEFAULT_OCCT_TIMEOUT_SECS,
    ));
    let done = AtomicUsize::new(0);
    let total = report.rows.len();
    let rows = parallel_map(&report.rows, default_assay_jobs(), |old| {
        let mut row = old.clone();
        row.recorded.fill_file_census();
        let occt = match (&row.occt, &row.occt_error) {
            (Some(r), _) => Ok(r.clone()),
            (None, e) => Err(e.clone().unwrap_or_else(|| "no OCCT report".to_string())),
        };
        let j = judge(&row.recorded, &occt, REL_BAND);
        (row.verdict, row.findings, row.diffs) = (j.verdict, j.findings, j.diffs);
        attach_refined(&bin, &mut row, timeout);
        let k = done.fetch_add(1, Ordering::Relaxed) + 1;
        if row.refined.is_some() || row.refined_note.is_some() {
            eprintln!(
                "  [{k}/{total}] {} ... {} ({:.1}s)",
                row.key(),
                row.verdict.label(),
                row.refined.as_ref().map_or(0.0, |x| x.occt_secs)
            );
        }
        row
    });
    let moved = rows
        .iter()
        .zip(&report.rows)
        .filter(|(new, old)| new.verdict != old.verdict)
        .count();
    for suite in &mut report.suites {
        suite.counts = VerdictCounts::of(rows.iter().filter(|r| r.suite == suite.name));
        println!("OCCT_PARITY suite {}: {}", suite.name, suite.counts.line());
    }
    report.rows = rows;
    report.band = REL_BAND;
    report.totals = VerdictCounts::of(&report.rows);
    report.distributions = distributions(&report.rows, REL_BAND);
    report.coverage = Coverage::of(&report.rows);
    report.adjudication = Some(print_summary(&report.rows, &report.occt_version));
    fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
        .unwrap_or_else(|e| panic!("cannot write {path:?}: {e}"));
    println!(
        "OCCT_PARITY rejudge: {moved} of {total} rows changed verdict; the kernel results are \
         those of commit {} ({})",
        report.commit,
        path.display()
    );
    print_reruns(&report);
}

/// Replay the cases of `OCCT_PARITY_CASES` on the kernel of this checkout,
/// run OCCT on their booleans, and put the rows in an existing report in
/// place of the rows it holds for those cases
/// (`ParityReport::replace_case`). The report's other rows are untouched;
/// `reruns` names each replayed case, the commit that replayed it, its
/// category, and its rows before and after. A case that is no longer
/// CORRECT leaves the compared set: its booleans are not compared, so it
/// has no row, and a table entry of it is reported absent.
///
/// All or nothing. A replay that failed — the case did not load (a seed
/// case without `OCCT_PARITY_SEED_DIRS`, say), its files could not be
/// written, the worker was cut off or handed back nothing — comes back
/// `ERROR` with no rows just as a kernel refusal does; it is refused, and
/// so is a case whose document is not the one the report recorded. The
/// test then fails and the report is not written.
///
/// The replay overwrites the case's STEP files under
/// `target/occt-parity/work/`: copy them first if the run's are evidence.
#[test]
#[ignore = "kernel 1.0 gate 1.4 measurement — needs the OCCT sidecar and an existing report"]
fn rerun_cases() {
    let Some(bin) = occt_boolean_bin() else {
        return;
    };
    let ids: Vec<String> = std::env::var("OCCT_PARITY_CASES")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    assert!(
        !ids.is_empty(),
        "rerun_cases: OCCT_PARITY_CASES names no case"
    );
    let (path, mut report) = read_report();
    let budget_secs = env_secs("ASSAY_CASE_TIMEOUT_SECS", DEFAULT_CASE_TIMEOUT_SECS);
    let occt_timeout = Duration::from_secs(env_secs(
        "OCCT_PARITY_OCCT_TIMEOUT_SECS",
        DEFAULT_OCCT_TIMEOUT_SECS,
    ));
    let keep = std::env::var_os("OCCT_PARITY_KEEP").is_some();
    let commit = resolve_git_commit();
    // As in the full run: the workers stay quiet about OCCT.
    std::env::set_var("OCCT_PARITY_WORKER", "1");

    let (outcomes, _wall) = run_batch_with_extra(
        &ids,
        default_assay_jobs(),
        Duration::from_secs(budget_secs),
        |id, budget| {
            let (o, rec) = evaluate_case_with_timeout(id, budget);
            (
                o,
                Some(serde_json::to_value(&rec).expect("serialize CaseRecording")),
            )
        },
    );
    assert_eq!(outcomes.len(), ids.len(), "driver lost a case outcome");

    // A replay that failed says nothing of the kernel. Its outcome is
    // ERROR or TIMEOUT with no rows, exactly what a case the kernel refuses
    // gives, so it is told apart here, before OCCT runs and before the
    // report is touched: one failed replay and nothing is replaced.
    let replays: Vec<(CaseOutcome, CaseRecording)> = outcomes
        .into_iter()
        .map(|(o, extra)| {
            let rec = extra
                .and_then(|v| serde_json::from_value::<CaseRecording>(v).ok())
                .unwrap_or_else(|| CaseRecording {
                    failure: Some(format!(
                        "the worker handed back no recording ({}: {})",
                        o.category.label(),
                        o.detail
                    )),
                    ..CaseRecording::default()
                });
            (o, rec)
        })
        .collect();
    let failed: Vec<String> = replays
        .iter()
        .filter_map(|(o, rec)| Some(format!("{}: {}", o.id, rec.failure.as_ref()?)))
        .collect();
    assert!(
        failed.is_empty(),
        "rerun_cases: {} of {} replay(s) failed; the report is unchanged:\n  {}",
        failed.len(),
        replays.len(),
        failed.join("\n  ")
    );

    let mut taken = Vec::new();
    for (o, rec) in replays {
        let category = o.category.label();
        println!("OCCT_PARITY rerun {}: {category} — {}", o.id, o.detail);
        assert_eq!(
            category == CORRECT,
            o.category == Category::SupportedCorrect
        );
        let steps = if o.category == Category::SupportedCorrect {
            assert_eq!(
                rec.steps.len(),
                rec.booleans,
                "{}: recorded steps were lost",
                o.id
            );
            rec.steps
        } else {
            Vec::new()
        };
        let rows = parallel_map(&steps, default_assay_jobs(), |step| {
            judge_step(&bin, "rerun", &o.id, step.clone(), occt_timeout)
        });
        for r in &rows {
            print!("{}", row_text(r));
        }
        taken.push(CaseReplay {
            case: o.id,
            category,
            failure: None,
            document: rec.document,
            rows,
        });
    }
    let agreeing: Vec<RecordedStep> = taken
        .iter()
        .flat_map(|t| &t.rows)
        .filter(|r| r.verdict == Verdict::Agree)
        .map(|r| r.recorded.clone())
        .collect();
    report
        .replace_cases(&commit, taken)
        .unwrap_or_else(|e| panic!("rerun_cases: {e}; the report is unchanged"));
    if !keep {
        agreeing.iter().for_each(remove_step_files);
    }
    for s in &report.suites {
        println!("OCCT_PARITY suite {}: {}", s.name, s.counts.line());
    }
    report.adjudication = Some(print_summary(&report.rows, &report.occt_version));
    print_reruns(&report);
    fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
        .unwrap_or_else(|e| panic!("cannot write {path:?}: {e}"));
}

/// The cases of a report that were replayed after its run, one line each.
fn print_reruns(report: &ParityReport) {
    if report.reruns.is_empty() {
        return;
    }
    println!(
        "OCCT_PARITY the run is commit {}'s; {} case(s) replayed since:",
        report.commit,
        report.reruns.len()
    );
    for r in &report.reruns {
        println!("OCCT_PARITY rerun {}", r.line());
    }
}

/// Print a table entry, as JSON, for every row of an existing report that
/// does not agree and has no entry that still matches it — verdict `OPEN`,
/// the row's measured values filled in. An entry is written by replacing
/// `OPEN` and the note; the measured values are the row's, not the
/// writer's.
#[test]
#[ignore = "kernel 1.0 gate 1.4 measurement — needs an existing report"]
fn adjudication_entries() {
    let (_, report) = read_report();
    let table = adjudication_table();
    let entries: Vec<Adjudication> = report
        .rows
        .iter()
        .filter(|r| !r.verdict.agrees())
        .filter(|r| {
            let now = Fingerprint::of(r);
            !table
                .rows
                .iter()
                .any(|a| a.key() == r.key() && a.measured.matches(&now).is_ok())
        })
        .map(|r| Adjudication {
            case: r.case_id.clone(),
            step: r.recorded.step,
            verdict: AdjudicatedAs::Open,
            measured: Fingerprint::of(r),
            note: String::new(),
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&entries).unwrap());
}

/// Print the summary of an existing report again (no OCCT, no kernel), and
/// apply the adjudication table as it is now: the report's `adjudication`
/// block — what the scoreboard counts — is rewritten, nothing else of it.
#[test]
#[ignore = "kernel 1.0 gate 1.4 measurement — needs an existing report"]
fn summary() {
    let (path, mut report) = read_report();
    for s in &report.suites {
        println!("OCCT_PARITY suite {}: {}", s.name, s.counts.line());
    }
    report.adjudication = Some(print_summary(&report.rows, &report.occt_version));
    print_reruns(&report);
    fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
        .unwrap_or_else(|e| panic!("cannot write {path:?}: {e}"));
}

// ── The full run ────────────────────────────────────────────────────────────

struct Suite {
    name: String,
    source: String,
    case_ids: Vec<String>,
}

fn suites() -> Vec<Suite> {
    let wanted = std::env::var("OCCT_PARITY_SUITES")
        .unwrap_or_else(|_| "pair-matrix,corpus,seeds".to_string());
    let mut out = Vec::new();
    for name in wanted.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        match name {
            "pair-matrix" => {
                let seeds = env_secs("PAIR_MATRIX_SEEDS", 3).max(1);
                let mut case_ids = Vec::new();
                for pair in ALL_SURFACE_PAIRS {
                    if !pair.is_buildable() {
                        continue;
                    }
                    for op in MatrixOp::ALL {
                        for seed in 0..seeds {
                            case_ids.push(pair.case_id(op, seed));
                        }
                    }
                }
                out.push(Suite {
                    name: "pair-matrix".to_string(),
                    source: format!("assay::pair_matrix, {seeds} seed(s) per pair and op"),
                    case_ids,
                });
            }
            "corpus" => {
                let dir = corpus_dir();
                out.push(Suite {
                    name: "corpus".to_string(),
                    case_ids: corpus_cases(&dir).into_iter().map(|c| c.id).collect(),
                    source: dir.display().to_string(),
                });
            }
            "seeds" => {
                for (name, dir) in seed_dirs() {
                    out.push(Suite {
                        name,
                        case_ids: corpus_cases(&dir).into_iter().map(|c| c.id).collect(),
                        source: dir.display().to_string(),
                    });
                }
            }
            other => {
                panic!("OCCT_PARITY_SUITES: unknown suite {other:?} (pair-matrix, corpus, seeds)")
            }
        }
    }
    out
}

/// Run `work` over `items` on `jobs` threads, results in input order.
fn parallel_map<T: Sync, R: Send>(
    items: &[T],
    jobs: usize,
    work: impl Fn(&T) -> R + Sync,
) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let out: Mutex<Vec<(usize, R)>> = Mutex::new(Vec::with_capacity(items.len()));
    std::thread::scope(|s| {
        for _ in 0..jobs.clamp(1, items.len().max(1)) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= items.len() {
                    break;
                }
                let r = work(&items[i]);
                out.lock().unwrap().push((i, r));
            });
        }
    });
    let mut v = out.into_inner().unwrap();
    v.sort_by_key(|&(i, _)| i);
    v.into_iter().map(|(_, r)| r).collect()
}

#[test]
#[ignore] // the full parity run; --release -- --ignored --exact --nocapture
fn occt_parity() {
    let Some(bin) = occt_boolean_bin() else {
        return;
    };
    let budget_secs = env_secs("ASSAY_CASE_TIMEOUT_SECS", DEFAULT_CASE_TIMEOUT_SECS);
    let occt_timeout = Duration::from_secs(env_secs(
        "OCCT_PARITY_OCCT_TIMEOUT_SECS",
        DEFAULT_OCCT_TIMEOUT_SECS,
    ));
    let jobs = default_assay_jobs();
    let keep = std::env::var_os("OCCT_PARITY_KEEP").is_some();
    // The subprocess workers inherit this and stay quiet about OCCT; set
    // before any thread exists.
    std::env::set_var("OCCT_PARITY_WORKER", "1");

    let started = Instant::now();
    let mut summaries = Vec::new();
    let mut rows: Vec<ParityRow> = Vec::new();
    let mut documents: BTreeMap<String, String> = BTreeMap::new();
    let mut occt_version = String::new();

    for suite in suites() {
        eprintln!(
            "=== OCCT parity: suite {} — {} case(s) from {} ===",
            suite.name,
            suite.case_ids.len(),
            suite.source
        );
        let (outcomes, _wall) = run_batch_with_extra(
            &suite.case_ids,
            jobs,
            Duration::from_secs(budget_secs),
            |id, budget| {
                let (o, rec) = evaluate_case_with_timeout(id, budget);
                (
                    o,
                    Some(serde_json::to_value(&rec).expect("serialize CaseRecording")),
                )
            },
        );
        assert_eq!(
            outcomes.len(),
            suite.case_ids.len(),
            "driver lost a case outcome"
        );

        let mut categories: BTreeMap<String, usize> = BTreeMap::new();
        let mut work: Vec<(String, RecordedStep)> = Vec::new();
        let (mut correct, mut correct_without_boolean) = (0usize, 0usize);
        let (mut recording_total, mut recording_max) = (0.0f64, 0.0f64);
        for (o, extra) in outcomes {
            *categories.entry(o.category.label()).or_insert(0) += 1;
            // A killed (timed out) worker hands back no recording.
            let rec: Option<CaseRecording> = extra.and_then(|v| serde_json::from_value(v).ok());
            if let Some(rec) = &rec {
                recording_total += rec.capture_secs;
                recording_max = recording_max.max(rec.capture_secs);
                if let Some(d) = &rec.document {
                    documents.insert(o.id.clone(), d.clone());
                }
            }
            if o.category != Category::SupportedCorrect {
                continue;
            }
            correct += 1;
            let rec = rec.unwrap_or_else(|| panic!("{}: CORRECT without a recording", o.id));
            assert_eq!(
                rec.steps.len(),
                rec.booleans,
                "{}: recorded steps were lost",
                o.id
            );
            if rec.steps.is_empty() {
                correct_without_boolean += 1;
            }
            work.extend(rec.steps.into_iter().map(|s| (o.id.clone(), s)));
        }
        eprintln!(
            "  {} CORRECT case(s), {} boolean step(s) to run through OCCT on {jobs} thread(s); \
             recording took {recording_total:.1}s in all, {recording_max:.1}s at most in one case",
            correct,
            work.len()
        );

        let done = AtomicUsize::new(0);
        let total = work.len();
        let suite_rows = parallel_map(&work, jobs, |(case_id, step)| {
            let row = judge_step(&bin, &suite.name, case_id, step.clone(), occt_timeout);
            let k = done.fetch_add(1, Ordering::Relaxed) + 1;
            eprintln!(
                "  [{k}/{total}] {case_id} step {} {} ... {} ({:.1}s)",
                step.step,
                step.op.arg(),
                row.verdict.label(),
                row.occt_secs
            );
            row
        });
        for r in &suite_rows {
            if let Some(v) = r.occt.as_ref().map(|o| o.occt_version.clone()) {
                occt_version = v;
            }
            // An AGREE_REFINED row keeps its files: they are what its
            // refined reading can be measured from again.
            if r.verdict == Verdict::Agree && !keep {
                remove_step_files(&r.recorded);
            }
        }
        if !keep {
            // Drop the directories that held only AGREE rows.
            for id in &suite.case_ids {
                let _ = fs::remove_dir(case_work_dir(id));
            }
        }
        let counts = VerdictCounts::of(&suite_rows);
        println!("OCCT_PARITY suite {}: {}", suite.name, counts.line());
        println!(
            "OCCT_PARITY suite {} categories: {}",
            suite.name,
            categories
                .iter()
                .map(|(k, n)| format!("{k} {n}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        summaries.push(SuiteSummary {
            name: suite.name.clone(),
            source: suite.source,
            cases: suite.case_ids.len(),
            categories,
            correct_cases: correct,
            correct_cases_without_boolean: correct_without_boolean,
            recording_secs_total: (recording_total * 10.0).round() / 10.0,
            recording_secs_max: (recording_max * 10.0).round() / 10.0,
            counts,
        });
        rows.extend(suite_rows);
        // The report so far, so a later suite that dies does not take this
        // one with it.
        let prov = RunProvenance::capture(jobs, budget_secs, started.elapsed().as_secs_f64());
        write_report(&summaries, &rows, &documents, &occt_version, &prov);
    }

    let prov = RunProvenance::capture(jobs, budget_secs, started.elapsed().as_secs_f64());
    eprintln!("{}", prov.summary_line());
    print_summary(&rows, &occt_version);

    let path = write_report(&summaries, &rows, &documents, &occt_version, &prov);
    eprintln!("report written to {}", path.display());
}

/// The run's summary on stdout: every row that is not AGREE, what differs
/// on them, the measured distributions, the totals.
fn print_summary(rows: &[ParityRow], occt_version: &str) -> AdjudicationSummary {
    let totals = VerdictCounts::of(rows);
    let dists = distributions(rows, REL_BAND);

    println!(
        "OCCT_PARITY rows that agree with their sampled curves refined ({}):",
        totals.agree_refined
    );
    for r in rows.iter().filter(|r| r.verdict == Verdict::AgreeRefined) {
        print!("{}", row_text(r));
    }
    println!("OCCT_PARITY non-AGREE rows ({}):", totals.open());
    for r in rows.iter().filter(|r| !r.verdict.agrees()) {
        print!("{}", row_text(r));
    }
    println!("OCCT_PARITY non-AGREE rows by what differs:");
    for (what, n) in finding_signatures(rows) {
        println!("  {n:>5}  {what}");
    }
    println!("OCCT_PARITY relative differences (band {REL_BAND:.0e}):");
    for (name, d) in &dists {
        println!("  {name}: {}", d.line());
        let decades: Vec<String> = d.decades.iter().map(|(k, n)| format!("{k}:{n}")).collect();
        println!("      per decade: {}", decades.join(" "));
    }
    let coverage = Coverage::of(rows);
    println!(
        "OCCT_PARITY kernel results without an exact kernel volume {} / area {} of {} rows \
         (judged through OCCT's reading of the kernel's result)",
        coverage.rows_without_kernel_result_volume,
        coverage.rows_without_kernel_result_area,
        totals.total()
    );
    println!(
        "OCCT_PARITY rows carrying a sampled intersection curve: {} ({} of the {} DISAGREE)",
        coverage.rows_with_sampled_curves,
        coverage.disagree_rows_with_sampled_curves,
        totals.disagree
    );
    let refined: Vec<&ParityRow> = rows.iter().filter(|r| r.refined.is_some()).collect();
    let from = |v: Verdict| {
        refined
            .iter()
            .filter(|r| r.refined.as_ref().is_some_and(|x| x.raw_verdict == v))
            .count()
    };
    println!(
        "OCCT_PARITY refined reading: {} rows read a second time ({} DISAGREE, {} OCCT_FAILED, \
         {} EXPORT_MISMATCH as exported) — now {}; {} rows that should have one have none",
        refined.len(),
        from(Verdict::Disagree),
        from(Verdict::OcctFailed),
        from(Verdict::ExportMismatch),
        VerdictCounts::of(refined.iter().copied()).line(),
        rows.iter().filter(|r| r.refined_note.is_some()).count()
    );
    println!(
        "OCCT_PARITY totals (OCCT {occt_version}): {}",
        totals.line()
    );
    // Rows with a finding no refined reading answers, and those of them a
    // clean refined reading would otherwise have made AGREE_REFINED.
    let withheld: Vec<&ParityRow> = rows
        .iter()
        .filter(|r| r.refined.as_ref().is_some_and(|x| !x.withheld.is_empty()))
        .collect();
    let held_back = withheld
        .iter()
        .filter(|r| {
            r.refined
                .as_ref()
                .is_some_and(|x| x.verdict == Verdict::Agree)
        })
        .count();
    let ratio = refined
        .iter()
        .filter_map(|r| r.refined.as_ref()?.max_sagitta_over_chord)
        .reduce(f64::max);
    println!(
        "OCCT_PARITY refined reading: largest sagitta of a chord {} of its length (measured \
         regime: up to {MAX_SAGITTA_OVER_CHORD}); {} rows carry a finding no refined reading \
         answers (a difference of shape as exported, or a curve outside that regime), {held_back} \
         of them kept from AGREE_REFINED by it alone",
        ratio.map_or_else(|| "—".to_string(), |x| format!("{x:.4}")),
        withheld.len(),
    );
    let adjudication = adjudicate(rows, &adjudication_table());
    for (what, list) in [
        (
            "outstanding, adjudicated KERNEL_WRONG",
            &adjudication.kernel_wrong,
        ),
        ("outstanding, adjudicated EXPORT", &adjudication.export),
        ("not adjudicated, no entry", &adjudication.unlisted),
        ("not adjudicated, entry OPEN", &adjudication.open),
        ("not adjudicated, entry STALE", &adjudication.stale),
        (
            "entry obsolete (its row agrees; delete it)",
            &adjudication.obsolete,
        ),
        ("entry absent from this report", &adjudication.absent),
    ] {
        for item in list {
            println!("OCCT_PARITY {what}: {item}");
        }
    }
    println!("OCCT_PARITY adjudication: {}", adjudication.line());
    adjudication
}

/// Write the report of the suites run so far; returns its path.
fn write_report(
    suites: &[SuiteSummary],
    rows: &[ParityRow],
    documents: &BTreeMap<String, String>,
    occt_version: &str,
    prov: &RunProvenance,
) -> PathBuf {
    let report = ParityReport {
        commit: resolve_git_commit(),
        occt_version: occt_version.to_string(),
        band: REL_BAND,
        suites: suites.to_vec(),
        totals: VerdictCounts::of(rows),
        distributions: distributions(rows, REL_BAND),
        coverage: Coverage::of(rows),
        run: prov.to_json(None),
        adjudication: Some(adjudicate(rows, &adjudication_table())),
        reruns: Vec::new(),
        documents: documents.clone(),
        rows: rows.to_vec(),
    };
    let path = report_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("cannot create {parent:?}: {e}"));
    }
    fs::write(&path, serde_json::to_string_pretty(&report).unwrap())
        .unwrap_or_else(|e| panic!("cannot write {path:?}: {e}"));
    path
}
