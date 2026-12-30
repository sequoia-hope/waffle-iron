//! Kernel 1.0 gate 1.4 — the independent-kernel oracle's verdict
//! (`docs/kernel_1_0.md` §1 "Gate 1 — Correct" item 4): every boolean a
//! CORRECT case asks the kernel for is also run through OpenCASCADE as a
//! black box ([`crate::occt_sidecar`]) and the two results are compared.
//!
//! This module is the pure part: what a recorded boolean step looks like on
//! disk ([`RecordedStep`]), how one is judged against OCCT's report
//! ([`judge`]), and the report ([`ParityReport`]). The runner is
//! `tests/assay_occt_parity.rs`; the operands come from
//! [`crate::recording_kernel::RecordingKernel`].
//!
//! ## What is compared
//!
//! For one boolean `A op B` there are four shapes: the operands as OCCT read
//! them from the kernel's STEP export, OCCT's own result, and the kernel's
//! result — once as the kernel measures it and once as OCCT reads it back.
//!
//! 1. **The operands as read** against the kernel's own measures of them
//!    (validity by OCCT's checker, body count, volume, area, faces per
//!    surface type). A failure here is an `EXPORT_MISMATCH`: OCCT did not
//!    compute on the kernel's operand, so its result says nothing about the
//!    kernel's boolean.
//! 2. **OCCT's own account of its boolean** (an error alert, no result, a
//!    result its own checker rejects): `OCCT_FAILED`.
//! 3. **The results**: body count, volume, area, area per surface type and
//!    the face census. A failure is a `DISAGREE`. Volume and area are the
//!    kernel's own exact measure against OCCT's measure of OCCT's result —
//!    where the kernel has one. It integrates exactly only where every face
//!    has a closed form (`KernelIntrospect::solid_volume` and
//!    `solid_surface_area` refuse, typed, an oblique cone section, a torus
//!    patch, a quadric-pair curve, an arc-bounded curved face). Where it has
//!    none, the row says so and what is judged is OCCT's measure of the
//!    kernel's result as read against OCCT's measure of its own — one
//!    integrator on both, at the price of leaning on the STEP export.
//! 4. **The kernel's result as read back** against the kernel's own measures
//!    of it: also `EXPORT_MISMATCH`, reported after a disagreement.
//!
//! ## The face census
//!
//! Two correct kernels do not split a surface into the same faces: one keeps
//! a cylinder as a single face with a seam, another as two halves, and a
//! boolean leaves fragments either may or may not merge. Raw face counts are
//! therefore recorded on every row but are not a verdict. The census that is
//! judged counts DISTINCT SURFACES per type — faces that lie on one surface
//! in space (the same plane; the same axis and radius; the same apex, axis
//! and half-angle; …) count once — and it is taken by ONE procedure on both
//! results: OCCT reads the kernel's result back and the sidecar compares the
//! surface geometry OCCT holds, exactly as it does for OCCT's own result.
//! The area per surface type needs no merging and is judged as well,
//! likewise measured by OCCT on both results.
//!
//! OCCT's own face merge (`ShapeUpgrade_UnifySameDomain`) is recorded too
//! and noted when it differs, but not judged: it does not merge every pair
//! of faces on one surface (two halves of a cone that would close into a
//! periodic face stay two), so a difference there is OCCT's, not a kernel's.
//!
//! ## Evidence on a row that is not AGREE
//!
//! Volume and area cannot tell where two results differ, nor which of two
//! kernels is off; and where the kernel has no exact measure they are read
//! through an export that writes a quadric-pair intersection curve as
//! chords. So every row that is not `AGREE` gets a second OCCT run that
//! adds [`Evidence`]. It never changes a verdict: it is there for whoever
//! adjudicates the row.
//!
//! - **Vertex distances** ([`VertexDistances`]): the largest distance from
//!   a vertex of one result to the boundary of the other. The kernel's
//!   vertices — the sample points of a sampled curve included — are exact
//!   points of its result, so "kernel → OCCT" says, at the precision of the
//!   geometry, whether the kernel's corners and curves lie on OCCT's
//!   result. "OCCT → kernel" is limited by the chords of a sampled curve; a
//!   distance far beyond their sagitta is a place where OCCT's result has
//!   boundary and the kernel's has none. Two things inflate "kernel →
//!   OCCT" that are not the kernel's geometry: the STEP reader adds a
//!   vertex where an edge crosses its surface's seam (on a chord, when the
//!   edge is a sampled curve), and OCCT's result reaches a point only to
//!   within its own tolerance (`max_tolerance` of the row's OCCT result).
//! - **The operands' overlap** ([`OverlapEvidence`]): V(A ∩ B) estimated on
//!   a lattice by OCCT's point classifier — no boolean involved — beside
//!   the overlap each result implies ([`implied_overlap`]). A third
//!   measurement: when two results differ grossly it says which one the
//!   operands side with. Its resolution is one lattice cell.
//!
//! ## The band
//!
//! [`REL_BAND`] is one relative band for every volume and area comparison:
//! `|x − y| / max(|x|, |y|)`. It is a starting value, not a measured one —
//! each report carries the distribution of every difference it took
//! ([`Distribution`]), split by whether the shapes carry a sampled
//! intersection curve, so the band can be set from data. The band is never
//! widened to make a row agree: a row outside it is a finding to adjudicate.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::occt_sidecar::{
    FaceCensus, OcctBooleanReport, OcctMeasures, OcctOp, OcctShape, OverlapLattice, VertexDistances,
};
use crate::recording_kernel::{BooleanCall, KernelMeasures, ResultCapture};

/// Relative band for volume and area (see the module docs). The kernel's
/// measures are exact integrals of analytic faces and OCCT's are adaptive
/// integrals asked for 1e-9, so on shapes both kernels hold analytically the
/// difference is expected orders of magnitude below this; the reports'
/// distributions are what confirm or correct it.
pub const REL_BAND: f64 = 1e-6;

/// `|x − y| / max(|x|, |y|)`; zero when both are zero.
pub fn rel_diff(x: f64, y: f64) -> f64 {
    let scale = x.abs().max(y.abs());
    if scale == 0.0 {
        0.0
    } else {
        (x - y).abs() / scale
    }
}

/// What the kernel answered, as recorded.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum KernelResult {
    /// One or more bodies, with the kernel's measures of them.
    Solids { measures: KernelMeasures },
    /// No material remains (`KernelError::BooleanEmptyResult`).
    Empty,
    /// Any other kernel error.
    Error { message: String },
}

/// One boolean step of a replayed document, with its STEP files on disk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecordedStep {
    /// Position among the booleans of the replay, from 0.
    pub step: usize,
    pub op: OcctOp,
    /// The feature whose step asked for the boolean.
    pub feature_id: Option<String>,
    /// That feature's position in the document's feature list.
    pub feature_index: Option<usize>,
    pub feature_name: Option<String>,
    /// The kernel's measures of operand A (the target) and B (the tool).
    pub a: KernelMeasures,
    pub b: KernelMeasures,
    pub result: KernelResult,
    /// STEP files; `None` when the kernel refused the export (the refusal is
    /// in `export_errors`) or there is no result to export.
    pub a_step: Option<PathBuf>,
    pub b_step: Option<PathBuf>,
    pub result_step: Option<PathBuf>,
    pub export_errors: Vec<String>,
    /// Sampled intersection curves in each STEP file (the kernel writes its
    /// one procedural curve, a quadric-pair intersection, as a polyline —
    /// `kernel_v2::step_export`), `[a, b, result]`. A shape with any is not
    /// held analytically by OCCT.
    pub sampled_curves: [usize; 3],
    /// Wall time the recording took (exports and the kernel's measures).
    pub capture_secs: f64,
}

impl RecordedStep {
    /// No shape of this step carries a sampled curve.
    pub fn is_analytic(&self) -> bool {
        self.sampled_curves == [0, 0, 0]
    }
}

fn count_sampled_curves(step_text: &str) -> usize {
    step_text.matches("B_SPLINE_CURVE_WITH_KNOTS").count()
}

fn doc_features(doc: &Value) -> Option<&Vec<Value>> {
    doc.get("tabs")?
        .as_array()?
        .first()?
        .pointer("/kind/features/features")?
        .as_array()
}

/// Write each recorded boolean's STEP files under `dir` (created) and return
/// the steps. `doc` — the replayed document — names the feature behind each.
pub fn write_steps(
    calls: &[BooleanCall],
    dir: &Path,
    doc: Option<&Value>,
) -> std::io::Result<Vec<RecordedStep>> {
    let features = doc.and_then(doc_features);
    let mut steps = Vec::with_capacity(calls.len());
    for call in calls {
        let mut export_errors = Vec::new();
        let mut sampled_curves = [0usize; 3];
        let mut put = |slot: usize,
                       name: &str,
                       step: &Result<String, String>|
         -> std::io::Result<Option<PathBuf>> {
            match step {
                Ok(text) => {
                    std::fs::create_dir_all(dir)?;
                    let path = dir.join(format!("step{:03}_{name}.step", call.index));
                    std::fs::write(&path, text)?;
                    sampled_curves[slot] = count_sampled_curves(text);
                    Ok(Some(path))
                }
                Err(e) => {
                    export_errors.push(format!("{name}: {e}"));
                    Ok(None)
                }
            }
        };
        let a_step = put(0, "a", &call.a.step)?;
        let b_step = put(1, "b", &call.b.step)?;
        let (result, result_step) = match &call.result {
            ResultCapture::Solids(cap) => (
                KernelResult::Solids {
                    measures: cap.measures.clone(),
                },
                put(2, "ours", &cap.step)?,
            ),
            ResultCapture::Empty => (KernelResult::Empty, None),
            ResultCapture::Error(e) => (KernelResult::Error { message: e.clone() }, None),
        };
        let feature_id = call.feature.map(|u| uuid::Uuid::from_u128(u).to_string());
        let feature = feature_id.as_deref().and_then(|id| {
            features?
                .iter()
                .enumerate()
                .find(|(_, f)| f.get("id").and_then(Value::as_str) == Some(id))
        });
        steps.push(RecordedStep {
            step: call.index,
            op: call.op,
            feature_index: feature.map(|(i, _)| i),
            feature_name: feature
                .and_then(|(_, f)| f.get("name").and_then(Value::as_str))
                .map(str::to_string),
            feature_id,
            a: call.a.measures.clone(),
            b: call.b.measures.clone(),
            result,
            a_step,
            b_step,
            result_step,
            export_errors,
            sampled_curves,
            capture_secs: call.capture_secs,
        });
    }
    Ok(steps)
}

/// The verdict of one boolean step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    /// Every compared measure agrees within the band.
    Agree,
    /// The two kernels' results differ.
    Disagree,
    /// OCCT gave no usable result (its own error, an invalid result by its
    /// own checker, a timeout, or a measure it could not take).
    OcctFailed,
    /// A shape as OCCT read it is not the shape the kernel exported.
    ExportMismatch,
    /// The kernel's boolean returned an error inside a case categorized
    /// CORRECT.
    KernelError,
}

impl Verdict {
    pub const ALL: [Verdict; 5] = [
        Verdict::Agree,
        Verdict::Disagree,
        Verdict::OcctFailed,
        Verdict::ExportMismatch,
        Verdict::KernelError,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Verdict::Agree => "AGREE",
            Verdict::Disagree => "DISAGREE",
            Verdict::OcctFailed => "OCCT_FAILED",
            Verdict::ExportMismatch => "EXPORT_MISMATCH",
            Verdict::KernelError => "KERNEL_ERROR",
        }
    }
}

/// What a finding is about; decides the verdict (see [`judge`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    /// An operand as OCCT read it is not the kernel's operand.
    OperandExport,
    /// OCCT's boolean failed by OCCT's own account.
    OcctFailure,
    /// The two results differ.
    Disagreement,
    /// The kernel's result as OCCT read it is not the kernel's result.
    ResultExport,
    /// A census could not be taken, so it was not compared.
    CensusUnavailable,
    /// The kernel's boolean errored.
    KernelError,
    /// Recorded, not judged (an OCCT warning, differing raw face counts).
    Note,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: FindingKind,
    pub text: String,
}

/// Every relative difference a row took (`None` = a side had no number).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Diffs {
    /// Result volume / area: the kernel's exact measure vs OCCT's measure of
    /// OCCT's result. The gate's comparison.
    pub result_volume: Option<f64>,
    pub result_area: Option<f64>,
    /// The same with ONE integrator on both sides: OCCT's measure of the
    /// kernel's result as read vs OCCT's measure of OCCT's result.
    pub result_volume_as_read: Option<f64>,
    pub result_area_as_read: Option<f64>,
    /// Kernel's own measure vs OCCT's measure of the same shape as read,
    /// `[a, b, result]`.
    pub export_volume: [Option<f64>; 3],
    pub export_area: [Option<f64>; 3],
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Judgement {
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
    pub diffs: Diffs,
}

struct Judge {
    band: f64,
    findings: Vec<Finding>,
}

impl Judge {
    fn add(&mut self, kind: FindingKind, text: String) {
        self.findings.push(Finding { kind, text });
    }

    /// A measured pair held to the band; returns the relative difference.
    fn band_check(
        &mut self,
        kind: FindingKind,
        what: &str,
        ours: Option<f64>,
        theirs: Option<f64>,
        ours_label: &str,
        theirs_label: &str,
    ) -> Option<f64> {
        let (x, y) = (ours?, theirs?);
        let d = rel_diff(x, y);
        if d > self.band {
            self.add(
                kind,
                format!(
                    "{what}: {ours_label} {x:.12e} vs {theirs_label} {y:.12e} \
                     (relative difference {d:.3e}, band {:.0e})",
                    self.band
                ),
            );
        }
        Some(d)
    }

    /// One shape as OCCT read it, against the kernel's measures of it.
    /// Returns its measures when OCCT produced any, and the volume / area
    /// differences.
    fn export_check<'a>(
        &mut self,
        kind: FindingKind,
        name: &str,
        kernel: &KernelMeasures,
        export_error: Option<&String>,
        read: Option<&'a OcctShape>,
    ) -> (Option<&'a OcctMeasures>, Option<f64>, Option<f64>) {
        if let Some(e) = export_error {
            self.add(
                kind,
                format!("{name}: the kernel refused the STEP export: {e}"),
            );
            return (None, None, None);
        }
        let Some(shape) = read else {
            self.add(kind, format!("{name}: OCCT was given no file"));
            return (None, None, None);
        };
        let Some(m) = shape.measures.as_ref().filter(|_| shape.read_ok) else {
            self.add(
                kind,
                format!(
                    "{name}: OCCT read no shape from the STEP file: {}",
                    shape.read_message
                ),
            );
            return (None, None, None);
        };
        if !m.valid {
            self.add(
                kind,
                format!(
                    "{name}: OCCT's checker rejects the shape as read: {}",
                    m.check
                ),
            );
        }
        if m.solids != kernel.solids {
            self.add(
                kind,
                format!(
                    "{name}: {} solid(s) exported, {} read",
                    kernel.solids, m.solids
                ),
            );
        }
        if m.faces_by_type != kernel.faces_by_type {
            self.add(
                kind,
                format!(
                    "{name}: faces per type exported {} vs read {}",
                    census_text(&kernel.faces_by_type),
                    census_text(&m.faces_by_type)
                ),
            );
        }
        // The kernel integrates a volume or an area exactly only where every
        // face has a closed form. Where it has none, the shape is compared
        // through OCCT's reading of it and the row says so.
        for u in &kernel.unmeasured {
            self.add(
                FindingKind::Note,
                format!("{name}: kernel has no exact {u}"),
            );
        }
        let dv = self.band_check(
            kind,
            &format!("{name} volume"),
            kernel.volume,
            m.volume,
            "kernel",
            "OCCT as read",
        );
        let da = self.band_check(
            kind,
            &format!("{name} area"),
            kernel.area,
            m.area,
            "kernel",
            "OCCT as read",
        );
        if m.volume.is_none() || m.area.is_none() {
            self.add(
                kind,
                format!("{name}: OCCT gave no volume or area for the shape as read"),
            );
        }
        (Some(m), dv, da)
    }
}

fn census_text(c: &FaceCensus) -> String {
    let parts: Vec<String> = c
        .entries()
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(k, n)| format!("{k} {n}"))
        .collect();
    if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(", ")
    }
}

/// Judge one recorded step against OCCT's report of the same boolean
/// (`Err` = the sidecar produced none). The verdict is the first of these
/// that has a finding: a kernel error, an operand export mismatch, an OCCT
/// failure, a disagreement, a result export mismatch, a measure OCCT could
/// not take; `AGREE` when there is none. Every finding is kept, whichever
/// decided.
///
/// Volume and area of the result are judged against the kernel's own exact
/// measure where it has one; OCCT's reading of the kernel's result is then
/// held to that measure by the export check. Where the kernel has none, the
/// reading is what is judged against OCCT's result, and the row notes it.
pub fn judge(
    step: &RecordedStep,
    occt: &Result<OcctBooleanReport, String>,
    band: f64,
) -> Judgement {
    let mut j = Judge {
        band,
        findings: Vec::new(),
    };
    let mut diffs = Diffs::default();
    let export_error = |name: &str| {
        step.export_errors
            .iter()
            .find(|e| e.starts_with(&format!("{name}:")))
    };

    if let KernelResult::Error { message } = &step.result {
        j.add(
            FindingKind::KernelError,
            format!("the kernel's boolean returned an error: {message}"),
        );
    }

    match occt {
        Err(e) => j.add(FindingKind::OcctFailure, format!("no OCCT report: {e}")),
        Ok(r) => {
            // 1. The operands as read.
            let (_, dv, da) = j.export_check(
                FindingKind::OperandExport,
                "operand A",
                &step.a,
                export_error("a"),
                Some(&r.a),
            );
            (diffs.export_volume[0], diffs.export_area[0]) = (dv, da);
            let (_, dv, da) = j.export_check(
                FindingKind::OperandExport,
                "operand B",
                &step.b,
                export_error("b"),
                Some(&r.b),
            );
            (diffs.export_volume[1], diffs.export_area[1]) = (dv, da);

            // 2. OCCT's own account of its boolean.
            if !r.boolean.attempted {
                j.add(
                    FindingKind::OcctFailure,
                    "OCCT did not run the boolean (an operand gave no shape)".to_string(),
                );
            } else if r.boolean.has_errors || r.result.is_none() {
                j.add(
                    FindingKind::OcctFailure,
                    format!("OCCT's boolean reports an error: {}", r.boolean.messages),
                );
            }
            if r.boolean.has_warnings {
                j.add(
                    FindingKind::Note,
                    format!("OCCT's boolean warns: {}", r.boolean.messages),
                );
            }
            if let Some(res) = &r.result {
                if !res.valid {
                    j.add(
                        FindingKind::OcctFailure,
                        format!("OCCT's own checker rejects OCCT's result: {}", res.check),
                    );
                }
            }

            // 3. The results.
            match (&step.result, &r.result) {
                (KernelResult::Empty, Some(res)) => {
                    if res.solids != 0 {
                        j.add(
                            FindingKind::Disagreement,
                            format!(
                                "the kernel's result is empty, OCCT's has {} solid(s), volume {:?} m³",
                                res.solids, res.volume
                            ),
                        );
                    }
                }
                (KernelResult::Solids { measures: ours }, Some(res)) => {
                    if res.solids == 0 {
                        j.add(
                            FindingKind::Disagreement,
                            format!(
                                "OCCT's result is empty, the kernel's has {} solid(s), volume {:?} m³",
                                ours.solids, ours.volume
                            ),
                        );
                    } else if res.solids != ours.solids {
                        j.add(
                            FindingKind::Disagreement,
                            format!("bodies: kernel {}, OCCT {}", ours.solids, res.solids),
                        );
                    }
                    diffs.result_volume = j.band_check(
                        FindingKind::Disagreement,
                        "result volume",
                        ours.volume,
                        res.volume,
                        "kernel",
                        "OCCT",
                    );
                    diffs.result_area = j.band_check(
                        FindingKind::Disagreement,
                        "result area",
                        ours.area,
                        res.area,
                        "kernel",
                        "OCCT",
                    );
                    if res.volume.is_none() || res.area.is_none() {
                        j.add(
                            FindingKind::OcctFailure,
                            "OCCT gave no volume or area for its own result".to_string(),
                        );
                    }
                    if ours.faces_by_type != res.faces_by_type {
                        j.add(
                            FindingKind::Note,
                            format!(
                                "raw faces per type (not judged): kernel {} vs OCCT {}",
                                census_text(&ours.faces_by_type),
                                census_text(&res.faces_by_type)
                            ),
                        );
                    }

                    // 4. The kernel's result as OCCT reads it back, and the
                    //    census taken by one procedure on both results.
                    let (read, dv, da) = j.export_check(
                        FindingKind::ResultExport,
                        "kernel result",
                        ours,
                        export_error("ours"),
                        r.ours.as_ref(),
                    );
                    (diffs.export_volume[2], diffs.export_area[2]) = (dv, da);
                    if let Some(read) = read {
                        // One integrator on both results: OCCT's. Where the
                        // kernel has an exact measure of its own, that one is
                        // the comparison (above) and the reading is held to
                        // it by the export check; where it has none, this is
                        // the comparison.
                        let pair = |x: Option<f64>, y: Option<f64>| match (x, y) {
                            (Some(x), Some(y)) => Some(rel_diff(x, y)),
                            _ => None,
                        };
                        diffs.result_volume_as_read = pair(read.volume, res.volume);
                        diffs.result_area_as_read = pair(read.area, res.area);
                        if ours.volume.is_none() {
                            j.band_check(
                                FindingKind::Disagreement,
                                "result volume, both measured by OCCT",
                                read.volume,
                                res.volume,
                                "kernel's result as read",
                                "OCCT's result",
                            );
                        }
                        if ours.area.is_none() {
                            j.band_check(
                                FindingKind::Disagreement,
                                "result area, both measured by OCCT",
                                read.area,
                                res.area,
                                "kernel's result as read",
                                "OCCT's result",
                            );
                        }
                        match (read.area_by_type, res.area_by_type) {
                            (Some(k), Some(o)) => {
                                for ((label, x), (_, y)) in k.entries().iter().zip(o.entries()) {
                                    j.band_check(
                                        FindingKind::Disagreement,
                                        &format!("result {label} area, both measured by OCCT"),
                                        Some(*x),
                                        Some(y),
                                        "kernel's result as read",
                                        "OCCT's result",
                                    );
                                }
                            }
                            _ => j.add(
                                FindingKind::CensusUnavailable,
                                "OCCT gave no area per surface type for one of the results"
                                    .to_string(),
                            ),
                        }
                        if read.surfaces_by_type != res.surfaces_by_type {
                            j.add(
                                FindingKind::Disagreement,
                                format!(
                                    "distinct surfaces per type: kernel {} vs OCCT {}",
                                    census_text(&read.surfaces_by_type),
                                    census_text(&res.surfaces_by_type)
                                ),
                            );
                        }
                        if read.unified_faces_by_type != res.unified_faces_by_type {
                            let text = |c: &Option<FaceCensus>| {
                                c.as_ref()
                                    .map_or_else(|| "not taken".to_string(), census_text)
                            };
                            j.add(
                                FindingKind::Note,
                                format!(
                                    "faces per type after OCCT's own merge (not judged): \
                                     kernel {} vs OCCT {}",
                                    text(&read.unified_faces_by_type),
                                    text(&res.unified_faces_by_type)
                                ),
                            );
                        }
                    } else {
                        j.add(
                            FindingKind::CensusUnavailable,
                            "the kernel's result was not read back, so the face census \
                             was not compared"
                                .to_string(),
                        );
                    }
                }
                // No OCCT result (already a finding) or a kernel error.
                _ => {}
            }
        }
    }

    let has = |k: FindingKind| j.findings.iter().any(|f| f.kind == k);
    let verdict = if has(FindingKind::KernelError) {
        Verdict::KernelError
    } else if has(FindingKind::OperandExport) {
        Verdict::ExportMismatch
    } else if has(FindingKind::OcctFailure) {
        Verdict::OcctFailed
    } else if has(FindingKind::Disagreement) {
        Verdict::Disagree
    } else if has(FindingKind::ResultExport) {
        Verdict::ExportMismatch
    } else if has(FindingKind::CensusUnavailable) {
        Verdict::OcctFailed
    } else {
        Verdict::Agree
    };
    Judgement {
        verdict,
        findings: j.findings,
        diffs,
    }
}

/// One row of the report: one boolean step of one case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParityRow {
    pub suite: String,
    pub case_id: String,
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
    pub diffs: Diffs,
    /// The step as recorded: op, feature, the kernel's measures, the STEP
    /// files (kept on disk for every row that is not `AGREE`).
    pub recorded: RecordedStep,
    /// OCCT's report (operands as read, its result, the kernel's result as
    /// read), or why there is none.
    pub occt: Option<OcctBooleanReport>,
    pub occt_error: Option<String>,
    /// Wall time of the OCCT run.
    pub occt_secs: f64,
    /// Evidence for the reader of a row that is not `AGREE`, never part of
    /// the verdict (see the module docs).
    #[serde(default)]
    pub evidence: Option<Evidence>,
    /// Why a row that is not `AGREE` carries none.
    #[serde(default)]
    pub evidence_note: Option<String>,
}

/// What a second OCCT run adds to a row that is not `AGREE`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    /// How far each result's vertices lie from the other's boundary; `None`
    /// when one of the two results is missing.
    pub vertex_distance: Option<VertexDistances>,
    /// The operands' overlap by point classification, and the overlap each
    /// result implies.
    pub overlap: Option<OverlapEvidence>,
}

/// V(A ∩ B) three ways: estimated on a lattice by OCCT's point classifier
/// (no boolean involved), and as each kernel's result implies it through
/// [`implied_overlap`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OverlapEvidence {
    pub lattice: OverlapLattice,
    /// From the kernel's result volume (its exact one, else OCCT's reading).
    pub implied_by_kernel: Option<f64>,
    /// From OCCT's result volume.
    pub implied_by_occt: Option<f64>,
}

/// The volume A and B share, given the volumes of A, B and `A op B`:
/// V(A ∪ B) = V(A) + V(B) − V(A ∩ B), V(A − B) = V(A) − V(A ∩ B).
pub fn implied_overlap(op: OcctOp, a: f64, b: f64, result: f64) -> f64 {
    match op {
        OcctOp::Union => a + b - result,
        OcctOp::Cut => a - result,
        OcctOp::Intersect => result,
    }
}

impl Evidence {
    /// Read the evidence out of an OCCT run made with `evidence` on, for the
    /// step `recorded`.
    pub fn of(recorded: &RecordedStep, occt: &OcctBooleanReport) -> Self {
        let read = |s: &OcctShape| s.measures.as_ref().and_then(|m| m.volume);
        let overlap = occt.overlap_lattice.map(|lattice| {
            let operands = read(&occt.a).zip(read(&occt.b));
            let kernel_result = match &recorded.result {
                KernelResult::Solids { measures } => measures
                    .volume
                    .or_else(|| occt.ours.as_ref().and_then(read)),
                KernelResult::Empty => Some(0.0),
                KernelResult::Error { .. } => None,
            };
            let occt_result = occt.result.as_ref().and_then(|m| m.volume);
            let implied = |v: Option<f64>| {
                operands
                    .zip(v)
                    .map(|((a, b), v)| implied_overlap(recorded.op, a, b, v))
            };
            OverlapEvidence {
                lattice,
                implied_by_kernel: implied(kernel_result),
                implied_by_occt: implied(occt_result),
            }
        });
        Evidence {
            vertex_distance: occt.vertex_distance,
            overlap,
        }
    }
}

/// Rows per verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct VerdictCounts {
    pub agree: usize,
    pub disagree: usize,
    pub occt_failed: usize,
    pub export_mismatch: usize,
    pub kernel_error: usize,
}

impl VerdictCounts {
    pub fn of<'a>(rows: impl IntoIterator<Item = &'a ParityRow>) -> Self {
        let mut c = Self::default();
        for r in rows {
            *match r.verdict {
                Verdict::Agree => &mut c.agree,
                Verdict::Disagree => &mut c.disagree,
                Verdict::OcctFailed => &mut c.occt_failed,
                Verdict::ExportMismatch => &mut c.export_mismatch,
                Verdict::KernelError => &mut c.kernel_error,
            } += 1;
        }
        c
    }

    pub const fn total(&self) -> usize {
        self.agree + self.disagree + self.occt_failed + self.export_mismatch + self.kernel_error
    }

    /// Rows that are not `AGREE` — each one is owed an adjudication.
    pub const fn open(&self) -> usize {
        self.total() - self.agree
    }

    pub fn line(&self) -> String {
        format!(
            "{} AGREE / {} DISAGREE / {} OCCT_FAILED / {} EXPORT_MISMATCH / \
             {} KERNEL_ERROR over {} boolean steps",
            self.agree,
            self.disagree,
            self.occt_failed,
            self.export_mismatch,
            self.kernel_error,
            self.total()
        )
    }
}

/// The distribution of one relative difference over the rows that took it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Distribution {
    pub n: usize,
    pub min: f64,
    pub median: f64,
    pub p90: f64,
    pub p99: f64,
    pub max: f64,
    /// Rows above [`REL_BAND`].
    pub above_band: usize,
    /// Rows per decade: key `1e-9` counts differences in `(1e-10, 1e-9]`,
    /// key `0` exact agreement.
    pub decades: BTreeMap<String, usize>,
}

impl Distribution {
    pub fn of(values: &[f64], band: f64) -> Self {
        let mut v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
        if v.is_empty() {
            return Self::default();
        }
        v.sort_by(f64::total_cmp);
        // Nearest-rank percentile.
        let pick = |q: f64| v[(((v.len() as f64) * q).ceil() as usize).clamp(1, v.len()) - 1];
        let mut decades = BTreeMap::new();
        for &x in &v {
            let key = if x == 0.0 {
                "0".to_string()
            } else {
                format!("1e{:+03}", x.log10().ceil() as i32)
            };
            *decades.entry(key).or_insert(0) += 1;
        }
        Self {
            n: v.len(),
            min: v[0],
            median: pick(0.5),
            p90: pick(0.9),
            p99: pick(0.99),
            max: v[v.len() - 1],
            above_band: v.iter().filter(|&&x| x > band).count(),
            decades,
        }
    }

    pub fn line(&self) -> String {
        if self.n == 0 {
            return "n 0".to_string();
        }
        format!(
            "n {} | min {:.1e} median {:.1e} p90 {:.1e} p99 {:.1e} max {:.1e} | above band {}",
            self.n, self.min, self.median, self.p90, self.p99, self.max, self.above_band
        )
    }
}

/// The distributions a report carries, by series name. `…/analytic` holds
/// the rows whose shapes carry no sampled curve, `…/sampled` the rest.
pub fn distributions(rows: &[ParityRow], band: f64) -> BTreeMap<String, Distribution> {
    let mut series: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let mut put = |name: &str, analytic: bool, value: Option<f64>| {
        if let Some(v) = value {
            let split = if analytic { "analytic" } else { "sampled" };
            series.entry(format!("{name}/{split}")).or_default().push(v);
        }
    };
    for r in rows {
        let s = &r.recorded;
        let analytic = s.is_analytic();
        put(
            "result volume: kernel vs OCCT",
            analytic,
            r.diffs.result_volume,
        );
        put("result area: kernel vs OCCT", analytic, r.diffs.result_area);
        put(
            "result volume: kernel's result as read vs OCCT",
            analytic,
            r.diffs.result_volume_as_read,
        );
        put(
            "result area: kernel's result as read vs OCCT",
            analytic,
            r.diffs.result_area_as_read,
        );
        for i in 0..3 {
            // A shape's own export difference depends on its own curves.
            let own = s.sampled_curves[i] == 0;
            put(
                "export volume: kernel vs OCCT as read",
                own,
                r.diffs.export_volume[i],
            );
            put(
                "export area: kernel vs OCCT as read",
                own,
                r.diffs.export_area[i],
            );
        }
    }
    series
        .into_iter()
        .map(|(k, v)| (k, Distribution::of(&v, band)))
        .collect()
}

/// How much of a run the kernel's own exact measures reach, and how much of
/// it OCCT holds analytically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Coverage {
    /// Rows whose kernel result is a solid the kernel has no exact volume
    /// for: their volume was judged through OCCT's reading of the result.
    pub rows_without_kernel_result_volume: usize,
    /// The same for surface area.
    pub rows_without_kernel_result_area: usize,
    /// Rows where an operand or the result carries a sampled curve.
    pub rows_with_sampled_curves: usize,
    /// `DISAGREE` rows among those.
    pub disagree_rows_with_sampled_curves: usize,
}

impl Coverage {
    pub fn of(rows: &[ParityRow]) -> Self {
        let mut c = Self::default();
        for r in rows {
            if let KernelResult::Solids { measures } = &r.recorded.result {
                c.rows_without_kernel_result_volume += usize::from(measures.volume.is_none());
                c.rows_without_kernel_result_area += usize::from(measures.area.is_none());
            }
            if !r.recorded.is_analytic() {
                c.rows_with_sampled_curves += 1;
                c.disagree_rows_with_sampled_curves += usize::from(r.verdict == Verdict::Disagree);
            }
        }
        c
    }
}

/// What one deciding finding compares, in a few words: the per-type area
/// findings fold into one, an export finding names its shape.
fn finding_subject(f: &Finding) -> String {
    let head = f.text.split(':').next().unwrap_or(&f.text).trim();
    match f.kind {
        FindingKind::OperandExport | FindingKind::ResultExport => {
            let shape = head.trim_end_matches(" volume").trim_end_matches(" area");
            format!("export of {shape}")
        }
        FindingKind::Disagreement if head.starts_with("result ") => {
            if head.contains("volume") {
                "volume".to_string()
            } else if head.starts_with("result area") {
                "area".to_string()
            } else {
                "area per surface type".to_string()
            }
        }
        _ => head.to_string(),
    }
}

/// What differs on the rows that are not `AGREE`: each row's findings that
/// decide a verdict, reduced to what they compare, and how many rows show
/// exactly that set. A row whose only differences are a volume and an area
/// reads differently from one whose body count differs; this is the table
/// that tells them apart.
pub fn finding_signatures(rows: &[ParityRow]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in rows.iter().filter(|r| r.verdict != Verdict::Agree) {
        let mut what: Vec<String> = r
            .findings
            .iter()
            .filter(|f| f.kind != FindingKind::Note)
            .map(finding_subject)
            .collect();
        what.sort_unstable();
        what.dedup();
        let key = format!("{}: {}", r.verdict.label(), what.join("; "));
        *counts.entry(key).or_insert(0) += 1;
    }
    let mut out: Vec<(String, usize)> = counts.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// One suite of a run (the pair matrix, the corpus, a prospector seed).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuiteSummary {
    pub name: String,
    /// Where its cases came from.
    pub source: String,
    pub cases: usize,
    /// Cases per kernel category (the same verdict the assay gives).
    pub categories: BTreeMap<String, usize>,
    pub correct_cases: usize,
    /// CORRECT cases that asked the kernel for no boolean.
    pub correct_cases_without_boolean: usize,
    /// Wall time the recording (STEP exports and the kernel's measures)
    /// added to the replays, over all cases, and the most in one case. It
    /// runs inside the case's CPU budget.
    pub recording_secs_total: f64,
    pub recording_secs_max: f64,
    pub counts: VerdictCounts,
}

/// `target/occt-parity/report.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParityReport {
    pub commit: String,
    pub occt_version: String,
    /// The relative band volume and area were held to.
    pub band: f64,
    pub suites: Vec<SuiteSummary>,
    pub totals: VerdictCounts,
    pub distributions: BTreeMap<String, Distribution>,
    pub coverage: Coverage,
    /// Build mode, jobs, budget, wall time.
    pub run: Value,
    pub rows: Vec<ParityRow>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::occt_sidecar::{AreaCensus, OcctBooleanStatus};

    const CUBE: f64 = 1e-6; // m³, a 10 mm cube
    const CUBE_AREA: f64 = 6e-4;

    fn planes(n: usize) -> FaceCensus {
        FaceCensus {
            plane: n,
            ..FaceCensus::default()
        }
    }

    fn plane_area(a: f64) -> AreaCensus {
        AreaCensus {
            plane: a,
            ..AreaCensus::default()
        }
    }

    fn kernel(volume: f64, area: f64, faces: usize) -> KernelMeasures {
        KernelMeasures {
            solids: 1,
            volume: Some(volume),
            area: Some(area),
            unmeasured: Vec::new(),
            faces,
            faces_by_type: planes(faces),
            area_by_type: Some(plane_area(area)),
        }
    }

    fn occt(volume: f64, area: f64, faces: usize) -> OcctMeasures {
        OcctMeasures {
            valid: true,
            check: "This shape seems to be valid".to_string(),
            volume: Some(volume),
            volume_rel_err: Some(1e-16),
            area: Some(area),
            area_rel_err: Some(1e-16),
            solids: 1,
            shells: 1,
            faces,
            edges: 0,
            vertices: 0,
            faces_by_type: planes(faces),
            area_by_type: Some(plane_area(area)),
            surfaces_by_type: planes(faces),
            unified_faces_by_type: Some(planes(faces)),
            other_surface_classes: BTreeMap::new(),
            max_tolerance: Some(1e-10),
        }
    }

    fn read(m: OcctMeasures) -> OcctShape {
        OcctShape {
            read_ok: true,
            read_message: String::new(),
            measures: Some(m),
        }
    }

    /// A cube less a corner cube: 875 mm³, 600 mm², nine faces.
    fn step() -> RecordedStep {
        RecordedStep {
            step: 0,
            op: OcctOp::Cut,
            feature_id: None,
            feature_index: None,
            feature_name: None,
            a: kernel(CUBE, CUBE_AREA, 6),
            b: kernel(CUBE, CUBE_AREA, 6),
            result: KernelResult::Solids {
                measures: kernel(875e-9, CUBE_AREA, 9),
            },
            a_step: Some(PathBuf::from("a.step")),
            b_step: Some(PathBuf::from("b.step")),
            result_step: Some(PathBuf::from("ours.step")),
            export_errors: Vec::new(),
            sampled_curves: [0, 0, 0],
            capture_secs: 0.0,
        }
    }

    fn report() -> OcctBooleanReport {
        OcctBooleanReport {
            occt_version: "7.9.2".to_string(),
            op: OcctOp::Cut,
            integration_eps: Some(1e-9),
            a: read(occt(CUBE, CUBE_AREA, 6)),
            b: read(occt(CUBE, CUBE_AREA, 6)),
            boolean: OcctBooleanStatus {
                attempted: true,
                has_errors: false,
                has_warnings: false,
                messages: String::new(),
            },
            result: Some(occt(875e-9, CUBE_AREA, 9)),
            ours: Some(read(occt(875e-9, CUBE_AREA, 9))),
            vertex_distance: None,
            overlap_lattice: None,
        }
    }

    fn verdict(step: &RecordedStep, r: OcctBooleanReport) -> Judgement {
        judge(step, &Ok(r), REL_BAND)
    }

    #[test]
    fn rel_diff_is_symmetric_and_zero_on_zero() {
        assert_eq!(rel_diff(0.0, 0.0), 0.0);
        assert_eq!(rel_diff(1.0, 0.0), 1.0);
        assert!((rel_diff(1.0, 1.0 + 1e-7) - rel_diff(1.0 + 1e-7, 1.0)).abs() < 1e-20);
        assert!((rel_diff(2.0, 2.0002) - 1e-4).abs() < 1e-8);
    }

    #[test]
    fn matching_results_agree() {
        let j = verdict(&step(), report());
        assert_eq!(j.verdict, Verdict::Agree, "{:?}", j.findings);
        assert!(j.findings.is_empty());
        assert_eq!(j.diffs.result_volume, Some(0.0));
        assert_eq!(j.diffs.export_volume, [Some(0.0); 3]);
    }

    #[test]
    fn a_volume_outside_the_band_disagrees_and_inside_it_agrees() {
        let mut r = report();
        r.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + 5e-6));
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::Disagree);
        assert!(j
            .findings
            .iter()
            .any(|f| f.text.starts_with("result volume")));
        assert!((j.diffs.result_volume.unwrap() - 5e-6).abs() < 1e-9);

        let mut r = report();
        r.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + 5e-8));
        assert_eq!(verdict(&step(), r).verdict, Verdict::Agree);
    }

    #[test]
    fn an_area_per_type_or_a_surface_census_difference_disagrees() {
        let mut r = report();
        let res = r.result.as_mut().unwrap();
        res.area_by_type = Some(AreaCensus {
            plane: CUBE_AREA * 0.5,
            cylinder: CUBE_AREA * 0.5,
            ..AreaCensus::default()
        });
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::Disagree);
        assert!(j
            .findings
            .iter()
            .any(|f| f.text.starts_with("result cylinder area")));

        let mut r = report();
        r.result.as_mut().unwrap().surfaces_by_type = planes(8);
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::Disagree);
        assert!(j
            .findings
            .iter()
            .any(|f| f.text.starts_with("distinct surfaces per type")));
    }

    #[test]
    fn raw_and_merged_face_counts_are_noted_not_judged() {
        let mut r = report();
        let res = r.result.as_mut().unwrap();
        res.faces_by_type = planes(11);
        res.unified_faces_by_type = Some(planes(10));
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::Agree);
        assert!(j.findings.iter().all(|f| f.kind == FindingKind::Note));
        assert_eq!(j.findings.len(), 2);

        // A merge OCCT could not take is noted the same way.
        let mut r = report();
        r.result.as_mut().unwrap().unified_faces_by_type = None;
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::Agree);
        assert_eq!(j.findings.len(), 1);
    }

    #[test]
    fn body_counts_and_emptiness_are_compared() {
        let mut r = report();
        r.result.as_mut().unwrap().solids = 2;
        assert_eq!(verdict(&step(), r).verdict, Verdict::Disagree);

        // The kernel says nothing remains.
        let mut s = step();
        s.result = KernelResult::Empty;
        s.result_step = None;
        let mut r = report();
        r.ours = None;
        assert_eq!(verdict(&s, r.clone()).verdict, Verdict::Disagree);
        let res = r.result.as_mut().unwrap();
        (res.solids, res.volume, res.area) = (0, Some(0.0), Some(0.0));
        assert_eq!(verdict(&s, r).verdict, Verdict::Agree);

        // OCCT says nothing remains, the kernel has a body.
        let mut r = report();
        let res = r.result.as_mut().unwrap();
        (res.solids, res.volume, res.area) = (0, Some(0.0), Some(0.0));
        res.area_by_type = Some(AreaCensus::default());
        res.surfaces_by_type = FaceCensus::default();
        assert_eq!(verdict(&step(), r).verdict, Verdict::Disagree);
    }

    #[test]
    fn an_operand_occt_reads_differently_is_an_export_mismatch_first() {
        // Invalid as read.
        let mut r = report();
        let a = r.a.measures.as_mut().unwrap();
        a.valid = false;
        a.check = "Faulty shapes in variables faulty_1".to_string();
        // …even when the results also differ.
        r.result.as_mut().unwrap().volume = Some(1.0);
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::ExportMismatch);
        assert!(j
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::OperandExport));
        assert!(j
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::Disagreement));

        // Another volume as read.
        let mut r = report();
        r.b.measures.as_mut().unwrap().volume = Some(CUBE * 1.001);
        assert_eq!(verdict(&step(), r).verdict, Verdict::ExportMismatch);

        // Not read at all.
        let mut r = report();
        r.a = OcctShape {
            read_ok: false,
            read_message: "Error: Problem with reading shape".to_string(),
            measures: None,
        };
        r.boolean.attempted = false;
        r.result = None;
        assert_eq!(verdict(&step(), r).verdict, Verdict::ExportMismatch);

        // The kernel refused to export it.
        let mut s = step();
        s.a_step = None;
        s.export_errors.push("a: STEP export failed".to_string());
        assert_eq!(verdict(&s, report()).verdict, Verdict::ExportMismatch);
    }

    #[test]
    fn occt_failures_are_occt_failed() {
        let mut r = report();
        r.boolean.has_errors = true;
        r.boolean.messages = "Error: the algorithm has failed".to_string();
        r.result = None;
        assert_eq!(verdict(&step(), r).verdict, Verdict::OcctFailed);

        let mut r = report();
        r.result.as_mut().unwrap().valid = false;
        assert_eq!(verdict(&step(), r).verdict, Verdict::OcctFailed);

        let j = judge(&step(), &Err("timed out".to_string()), REL_BAND);
        assert_eq!(j.verdict, Verdict::OcctFailed);

        // No area per surface type leaves the row unjudged, not agreed.
        let mut r = report();
        r.result.as_mut().unwrap().area_by_type = None;
        assert_eq!(verdict(&step(), r).verdict, Verdict::OcctFailed);
    }

    #[test]
    fn the_kernels_result_read_back_differently_is_an_export_mismatch() {
        let mut r = report();
        r.ours.as_mut().unwrap().measures.as_mut().unwrap().valid = false;
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::ExportMismatch);
        assert!(j
            .findings
            .iter()
            .all(|f| f.kind == FindingKind::ResultExport));

        // A disagreement outranks it.
        let mut r = report();
        r.ours.as_mut().unwrap().measures.as_mut().unwrap().valid = false;
        r.result.as_mut().unwrap().volume = Some(1.0);
        assert_eq!(verdict(&step(), r).verdict, Verdict::Disagree);
    }

    #[test]
    fn a_kernel_error_is_its_own_verdict() {
        let mut s = step();
        s.result = KernelResult::Error {
            message: "boolean failed".to_string(),
        };
        assert_eq!(verdict(&s, report()).verdict, Verdict::KernelError);
    }

    #[test]
    fn where_the_kernel_has_no_exact_measure_the_reading_is_judged() {
        // An operand without a kernel volume: noted, nothing to hold the
        // reading to.
        let mut s = step();
        s.a.volume = None;
        s.a.unmeasured.push("volume: no closed form".to_string());
        let j = verdict(&s, report());
        assert_eq!(j.verdict, Verdict::Agree);
        assert!(j.findings.iter().all(|f| f.kind == FindingKind::Note));
        assert_eq!(j.diffs.export_volume[0], None);

        // A result without one: OCCT's reading of it against OCCT's result.
        let mut s = step();
        let KernelResult::Solids { measures } = &mut s.result else {
            unreachable!()
        };
        measures.volume = None;
        measures
            .unmeasured
            .push("volume: no closed form".to_string());
        let j = verdict(&s, report());
        assert_eq!(j.verdict, Verdict::Agree);
        assert_eq!(j.diffs.result_volume, None);
        assert_eq!(j.diffs.result_volume_as_read, Some(0.0));
        let mut r = report();
        r.ours.as_mut().unwrap().measures.as_mut().unwrap().volume = Some(875e-9 * 1.001);
        assert_eq!(verdict(&s, r).verdict, Verdict::Disagree);
    }

    /// With an exact kernel volume that agrees with OCCT's result, a reading
    /// that differs is an export finding, not a disagreement of the booleans.
    #[test]
    fn a_reading_off_an_exact_kernel_measure_is_an_export_mismatch() {
        let mut r = report();
        r.ours.as_mut().unwrap().measures.as_mut().unwrap().volume = Some(875e-9 * 1.001);
        let j = verdict(&step(), r);
        assert_eq!(j.verdict, Verdict::ExportMismatch);
        assert!(j
            .findings
            .iter()
            .all(|f| f.kind == FindingKind::ResultExport));
        assert_eq!(j.diffs.result_volume, Some(0.0));
        assert!((j.diffs.result_volume_as_read.unwrap() - 1e-3).abs() < 1e-5);
    }

    #[test]
    fn a_missing_kernel_area_is_noted_and_the_area_is_still_compared() {
        let mut s = step();
        let KernelResult::Solids { measures } = &mut s.result else {
            unreachable!()
        };
        measures.area = None;
        measures
            .unmeasured
            .push("area: not implemented for arc-bounded faces".to_string());
        let j = verdict(&s, report());
        assert_eq!(j.verdict, Verdict::Agree, "{:?}", j.findings);
        assert!(j.findings.iter().all(|f| f.kind == FindingKind::Note));
        assert_eq!(j.diffs.result_area, None);
        assert_eq!(j.diffs.result_area_as_read, Some(0.0));

        // …through OCCT's reading of the kernel's result.
        let mut r = report();
        r.result.as_mut().unwrap().area = Some(CUBE_AREA * 1.01);
        let j = verdict(&s, r);
        assert_eq!(j.verdict, Verdict::Disagree);
        assert!(j
            .findings
            .iter()
            .any(|f| f.text.starts_with("result area, both measured by OCCT")));
    }

    #[test]
    fn implied_overlap_follows_inclusion_exclusion() {
        // The cubes of `report()`: 1000 each, sharing 125 (in mm³ here).
        assert_eq!(
            implied_overlap(OcctOp::Union, 1000.0, 1000.0, 1875.0),
            125.0
        );
        assert_eq!(implied_overlap(OcctOp::Cut, 1000.0, 1000.0, 875.0), 125.0);
        assert_eq!(
            implied_overlap(OcctOp::Intersect, 1000.0, 1000.0, 125.0),
            125.0
        );
    }

    #[test]
    fn evidence_sets_each_results_implied_overlap_beside_the_lattice() {
        let lattice = OverlapLattice {
            per_axis: 20,
            points: 8000,
            box_volume: 125e-9,
            volume: 125e-9,
            both: 8000,
            a_only: 0,
            b_only: 0,
            neither: 0,
            on: 0,
            failed: 0,
        };
        // OCCT's cut gave back A untouched; the kernel's removed the corner.
        let mut r = report();
        r.overlap_lattice = Some(lattice);
        r.result.as_mut().unwrap().volume = Some(CUBE);
        let e = Evidence::of(&step(), &r);
        assert_eq!(e.vertex_distance, None);
        let o = e.overlap.expect("lattice given");
        assert!((o.implied_by_kernel.unwrap() - 125e-9).abs() < 1e-21);
        assert_eq!(o.implied_by_occt, Some(0.0));

        // Without an exact kernel volume, OCCT's reading of the kernel's
        // result stands in; an empty kernel result is volume 0.
        let mut s = step();
        let KernelResult::Solids { measures } = &mut s.result else {
            unreachable!()
        };
        measures.volume = None;
        let o = Evidence::of(&s, &r).overlap.unwrap();
        assert!((o.implied_by_kernel.unwrap() - 125e-9).abs() < 1e-21);
        s.result = KernelResult::Empty;
        let o = Evidence::of(&s, &r).overlap.unwrap();
        assert_eq!(o.implied_by_kernel, Some(CUBE));

        // No lattice, no overlap evidence.
        assert_eq!(Evidence::of(&step(), &report()).overlap, None);
    }

    #[test]
    fn non_agree_rows_are_grouped_by_what_differs() {
        let row = |r: OcctBooleanReport| {
            let s = step();
            let j = verdict(&s, r);
            ParityRow {
                suite: "t".to_string(),
                case_id: "c".to_string(),
                verdict: j.verdict,
                findings: j.findings,
                diffs: j.diffs,
                recorded: s,
                occt: None,
                occt_error: None,
                occt_secs: 0.0,
                evidence: None,
                evidence_note: None,
            }
        };
        let off = |solids: usize| {
            let mut r = report();
            let res = r.result.as_mut().unwrap();
            res.volume = Some(875e-9 * 1.01);
            res.solids = solids;
            r
        };
        // A result whose planes OCCT measures larger, and an operand OCCT
        // reads with another volume.
        let mut areas = report();
        let res = areas.result.as_mut().unwrap();
        res.area = Some(CUBE_AREA * 1.01);
        res.area_by_type.as_mut().unwrap().plane = CUBE_AREA * 1.01;
        let mut operand = report();
        operand.a.measures.as_mut().unwrap().volume = Some(CUBE * 1.01);
        let rows = vec![
            row(report()),
            row(off(1)),
            row(off(1)),
            row(off(2)),
            row(areas),
            row(operand),
        ];
        assert_eq!(
            finding_signatures(&rows),
            vec![
                ("DISAGREE: volume".to_string(), 2),
                ("DISAGREE: area; area per surface type".to_string(), 1),
                ("DISAGREE: bodies; volume".to_string(), 1),
                ("EXPORT_MISMATCH: export of operand A".to_string(), 1),
            ]
        );
    }

    #[test]
    fn distribution_reports_percentiles_decades_and_the_band() {
        let d = Distribution::of(&[0.0, 1e-12, 3e-12, 2e-9, 5e-6], 1e-6);
        assert_eq!((d.n, d.above_band), (5, 1));
        assert_eq!((d.min, d.max), (0.0, 5e-6));
        assert_eq!(d.median, 3e-12);
        assert_eq!(d.decades["0"], 1);
        assert_eq!(d.decades["1e-12"], 1); // 1e-12 itself
        assert_eq!(d.decades["1e-11"], 1); // 3e-12
        assert_eq!(d.decades["1e-08"], 1); // 2e-9
        assert_eq!(d.decades["1e-05"], 1); // 5e-6
        assert_eq!(Distribution::of(&[], 1e-6).n, 0);
    }

    #[test]
    fn counts_and_series_split_by_sampled_curves() {
        let row = |sampled: [usize; 3], v: Verdict| {
            let mut s = step();
            s.sampled_curves = sampled;
            let j = verdict(&s, report());
            ParityRow {
                suite: "t".to_string(),
                case_id: "c".to_string(),
                verdict: v,
                findings: j.findings,
                diffs: j.diffs,
                recorded: s,
                occt: None,
                evidence: None,
                evidence_note: None,
                occt_error: None,
                occt_secs: 0.0,
            }
        };
        let rows = vec![
            row([0, 0, 0], Verdict::Agree),
            row([0, 0, 4], Verdict::Disagree),
        ];
        let c = VerdictCounts::of(&rows);
        assert_eq!((c.agree, c.disagree, c.total(), c.open()), (1, 1, 2, 1));
        assert_eq!(
            Coverage::of(&rows),
            Coverage {
                rows_without_kernel_result_volume: 0,
                rows_without_kernel_result_area: 0,
                rows_with_sampled_curves: 1,
                disagree_rows_with_sampled_curves: 1,
            }
        );
        let d = distributions(&rows, REL_BAND);
        assert_eq!(d["result volume: kernel vs OCCT/analytic"].n, 1);
        assert_eq!(d["result volume: kernel vs OCCT/sampled"].n, 1);
        // Per shape: 5 shapes without a sampled curve, 1 with.
        assert_eq!(d["export volume: kernel vs OCCT as read/analytic"].n, 5);
        assert_eq!(d["export volume: kernel vs OCCT as read/sampled"].n, 1);
    }

    #[test]
    fn steps_are_written_with_their_feature_and_curve_counts() {
        use crate::recording_kernel::ShapeCapture;
        let id = uuid::Uuid::from_u128(7);
        let doc = serde_json::json!({"tabs": [{"kind": {"features": {"features": [
            {"id": uuid::Uuid::from_u128(1).to_string(), "name": "Sketch 1"},
            {"id": id.to_string(), "name": "Cut 1"},
        ]}}}]});
        let cap = |text: &str| ShapeCapture {
            step: Ok(text.to_string()),
            measures: kernel(CUBE, CUBE_AREA, 6),
        };
        let calls = vec![BooleanCall {
            index: 0,
            op: OcctOp::Cut,
            feature: Some(7),
            a: cap("ISO-10303-21; B_SPLINE_CURVE_WITH_KNOTS B_SPLINE_CURVE_WITH_KNOTS"),
            b: ShapeCapture {
                step: Err("no solids to export".to_string()),
                measures: KernelMeasures::default(),
            },
            result: ResultCapture::Empty,
            capture_secs: 0.5,
        }];
        let dir = tempfile::tempdir().unwrap();
        let steps = write_steps(&calls, dir.path(), Some(&doc)).unwrap();
        assert_eq!(steps.len(), 1);
        let s = &steps[0];
        assert_eq!(s.feature_id.as_deref(), Some(id.to_string().as_str()));
        assert_eq!(
            (s.feature_index, s.feature_name.as_deref()),
            (Some(1), Some("Cut 1"))
        );
        assert_eq!(s.sampled_curves, [2, 0, 0]);
        assert!(!s.is_analytic());
        assert!(s.a_step.as_ref().unwrap().exists());
        assert_eq!((s.b_step.as_ref(), s.result_step.as_ref()), (None, None));
        assert_eq!(s.export_errors, vec!["b: no solids to export".to_string()]);
        assert_eq!(s.result, KernelResult::Empty);
        // Round-trips through the subprocess boundary.
        let back: Vec<RecordedStep> =
            serde_json::from_value(serde_json::to_value(&steps).unwrap()).unwrap();
        assert_eq!(back, steps);
    }
}
