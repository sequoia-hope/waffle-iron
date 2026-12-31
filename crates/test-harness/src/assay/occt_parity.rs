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
//!   operands side with. Its resolution is one lattice cell, and it is no
//!   better than the classifier: on corpus case `P0050`, step 1, OCCT
//!   classes a column of points outside operand A as inside it
//!   (`sidecars/occt/adjudication/rays.tcl` asks without the classifier).
//!
//! ## The band
//!
//! [`REL_BAND`] is one relative band for every volume and area comparison:
//! `|x − y| / max(|x|, |y|)`. Each report carries the distribution of every
//! difference it took ([`Distribution`]), split by whether the shapes carry
//! a sampled intersection curve. The band is never widened to make a row
//! agree: a row outside it is a finding to adjudicate.
//!
//! ## Sampled curves: the refined reading
//!
//! A shape that carries a sampled intersection curve reaches OCCT trimmed
//! along chords, and a volume or an area read through chords is off by the
//! slivers between each chord and its curve — 1e-6 to 1e-3 at the export's
//! density, on every side of the comparison (OCCT computes on the operands
//! as read, and the kernel's result is read back the same way). The band
//! above cannot decide such a row and is not widened for it. Instead the
//! sampling error is removed and measured: a row that is not `AGREE` and
//! carries a sampled curve is read a second time with every sampled curve
//! of its three files rewritten as a cubic that follows the curve
//! ([`crate::assay::step_refine`] — from the file's own points and its own
//! two surfaces, nothing asked of the kernel), and judged again by the same
//! [`judge`] at the same band ([`RefinedReading`]). What each reading moved
//! by between the two — the row's measured sampling error — is on the row
//! ([`SamplingError`]): the as-exported difference of an `AGREE_REFINED`
//! row lies within it plus the band.
//!
//! The second judgement decides the row, with two things it cannot
//! override ([`RefinedReading::withheld`]). A row is `AGREE_REFINED` only
//! when the refined reading finds nothing AND
//!
//! - every finding of the as-exported reading was of a kind chords can
//!   cause ([`sampling_can_cause`]: a volume, an area, an area per surface
//!   type, OCCT's checker on a result OCCT built from chord-trimmed
//!   operands). A body count, a census of distinct surfaces, an operand
//!   OCCT read differently: those are differences of shape, and one that
//!   is gone on the refined files is a thing to look at, not to pass;
//! - every sampled curve of its files lies in the regime the refinement
//!   was measured in: no chord with a sagitta beyond
//!   [`MAX_SAGITTA_OVER_CHORD`] of its length, no polyline that turns back
//!   on itself.
//!
//! Otherwise the row keeps its as-exported verdict and those findings.
//!
//! ## Adjudication
//!
//! A row that is neither `AGREE` nor `AGREE_REFINED` is owed a written
//! verdict. Those are a checked-in table ([`AdjudicationTable`],
//! `crates/test-harness/corpora/occt_parity_adjudications.json`; the
//! evidence is `docs/occt_parity_adjudication.md`), each entry carrying
//! what its row measured when it was written ([`Fingerprint`]): both
//! results and both operands, each side in absolute terms. [`adjudicate`]
//! holds a report against the table: an entry counts only while each of
//! those is still the shape that was adjudicated, to the band.
//!
//! Adjudicated is not passed. The figure the gate holds against its target
//! is [`AdjudicationSummary::outstanding`]: the rows not adjudicated plus
//! the rows adjudicated as the kernel's own (`KERNEL_WRONG`, `EXPORT`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::assay::step_refine::{
    file_census, refine_sampled_curves, FileCensus, RefineStats, MAX_SAGITTA_OVER_CHORD,
};
use crate::occt_sidecar::{
    AreaCensus, FaceCensus, OcctBooleanReport, OcctMeasures, OcctOp, OcctShape, OverlapLattice,
    VertexDistances,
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
    /// What each STEP file holds, counted from the file itself
    /// ([`file_census`]), `[a, b, result]`; `None` where there is no file
    /// or it could not be counted. It is what tells a face the reader cut
    /// at a seam from another census difference ([`reader_split_only`]).
    #[serde(default)]
    pub file_census: [Option<FileCensus>; 3],
    /// Wall time the recording took (exports and the kernel's measures).
    pub capture_secs: f64,
}

impl RecordedStep {
    /// No shape of this step carries a sampled curve.
    pub fn is_analytic(&self) -> bool {
        self.sampled_curves == [0, 0, 0]
    }

    /// Count the files that are still on disk and have no census yet (a
    /// report written before the census was recorded).
    pub fn fill_file_census(&mut self) {
        let paths = [&self.a_step, &self.b_step, &self.result_step];
        for (slot, path) in self.file_census.iter_mut().zip(paths) {
            if slot.is_none() {
                *slot = path
                    .as_ref()
                    .and_then(|p| std::fs::read_to_string(p).ok())
                    .and_then(|text| file_census(&text).ok());
            }
        }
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
        let mut census: [Option<FileCensus>; 3] = [None; 3];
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
                    census[slot] = file_census(text).ok();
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
            file_census: census,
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
    /// The reading as exported did not agree; with the sampled curves of
    /// the row's files refined, every compared measure agrees within the
    /// band ([`RefinedReading`]).
    AgreeRefined,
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
    pub const ALL: [Verdict; 6] = [
        Verdict::Agree,
        Verdict::AgreeRefined,
        Verdict::Disagree,
        Verdict::OcctFailed,
        Verdict::ExportMismatch,
        Verdict::KernelError,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Verdict::Agree => "AGREE",
            Verdict::AgreeRefined => "AGREE_REFINED",
            Verdict::Disagree => "DISAGREE",
            Verdict::OcctFailed => "OCCT_FAILED",
            Verdict::ExportMismatch => "EXPORT_MISMATCH",
            Verdict::KernelError => "KERNEL_ERROR",
        }
    }

    /// The two kernels agree: nothing to adjudicate.
    pub const fn agrees(self) -> bool {
        matches!(self, Verdict::Agree | Verdict::AgreeRefined)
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
    /// A file of the refined reading lies outside what the refinement was
    /// measured on ([`RefinedReading::withheld`]). [`judge`] never makes
    /// one.
    Refinement,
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
        file: Option<&FileCensus>,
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
            // A face the reader cut at its surface's seam is the same face.
            let split = file.is_some_and(|file| {
                reader_split_only(
                    &kernel.faces_by_type,
                    file,
                    &m.faces_by_type,
                    &m.surfaces_by_type,
                )
            });
            let (kind, what) = if split {
                (
                    FindingKind::Note,
                    "the reader split a periodic face at its surface's seam (not judged): faces",
                )
            } else {
                (kind, "faces")
            };
            self.add(
                kind,
                format!(
                    "{name}: {what} per type exported {} vs read {}",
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

/// The face census of a shape as read differs from the exported one only
/// by faces the reader split at a seam.
///
/// The kernel writes a face that winds around its surface — a band of a
/// cylinder between two circles, say — as one `ADVANCED_FACE` with two
/// bounds and no seam edge, which is legal STEP. OCCT's reader gives every
/// face of a periodic surface a seam and, where the face has none, cuts it
/// in two along one. The shape is the same; its raw face count is not.
///
/// A difference is the reader's when, with `file` the census of the file
/// the kernel wrote ([`file_census`]):
///
/// - the file holds the faces the kernel counted, and no plane or `other`
///   face was gained or lost;
/// - the shape as read lies on exactly the distinct surfaces of the file,
///   type by type — distinct surfaces against distinct surfaces, one rule
///   on both sides. A cut makes no surface;
/// - no curved type lost a face, and none gained more than a cut along
///   each seam of each of the FILE's seamless faces of that type can make:
///   one more face per seamless face, three more on a torus (two seams). A
///   type with no seamless face in the file may gain none.
///
/// This forgives a face count and nothing else. Where the kernel has an
/// exact volume or area of the shape, the reading is still held to it by
/// the band. Where it has none the export check holds the shape as read to
/// nothing further, and the comparison of the two results is what is left:
/// of the 46 shapes the rule forgives on the run of 2026-12-30, none has
/// an exact kernel area and 23 have no exact volume either.
pub fn reader_split_only(
    exported: &FaceCensus,
    file: &FileCensus,
    read: &FaceCensus,
    read_surfaces: &FaceCensus,
) -> bool {
    if file.faces_by_type != *exported
        || file.surfaces_by_type != *read_surfaces
        || exported.plane != read.plane
        || exported.other != read.other
    {
        return false;
    }
    let curved = |c: &FaceCensus| [c.cylinder, c.cone, c.sphere, c.torus];
    let more_per_face = [1, 1, 1, 3];
    (0..4).all(|i| {
        let (k, r) = (curved(exported)[i], curved(read)[i]);
        k <= r && r <= k + more_per_face[i] * curved(&file.seamless_by_type)[i]
    })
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
                step.file_census[0].as_ref(),
                export_error("a"),
                Some(&r.a),
            );
            (diffs.export_volume[0], diffs.export_area[0]) = (dv, da);
            let (_, dv, da) = j.export_check(
                FindingKind::OperandExport,
                "operand B",
                &step.b,
                step.file_census[1].as_ref(),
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
                                "the kernel's result is empty: OCCT's has {} solid(s), volume {:?} m³",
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
                                "OCCT's result is empty: the kernel's has {} solid(s), volume {:?} m³",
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
                        step.file_census[2].as_ref(),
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
    /// The second reading of a row that carries a sampled curve and did not
    /// agree as exported. When present, `verdict` is the one this reading
    /// gives the row ([`RefinedReading::row_verdict`]) and `findings`,
    /// `diffs` and `occt` stay the as-exported reading's.
    #[serde(default)]
    pub refined: Option<RefinedReading>,
    /// Why a row that should carry one does not (its verdict is then the
    /// as-exported reading's).
    #[serde(default)]
    pub refined_note: Option<String>,
}

impl ParityRow {
    /// `case#step`, the row's name in the adjudication table.
    pub fn key(&self) -> String {
        format!("{}#{}", self.case_id, self.recorded.step)
    }

    /// The findings and differences that decided the verdict: where there
    /// is a refined reading, its own findings and what it withholds an
    /// agreement for ([`RefinedReading::withheld`]).
    pub fn deciding(&self) -> (Vec<&Finding>, &Diffs) {
        match &self.refined {
            Some(r) => (r.findings.iter().chain(&r.withheld).collect(), &r.diffs),
            None => (self.findings.iter().collect(), &self.diffs),
        }
    }

    /// OCCT's report of the reading that decided the verdict.
    pub fn deciding_occt(&self) -> Option<&OcctBooleanReport> {
        match &self.refined {
            Some(r) => r.occt.as_ref(),
            None => self.occt.as_ref(),
        }
    }

    /// What differs on the row, in a few words: its deciding findings
    /// reduced to what they compare (an area finding names its surface
    /// type, an export finding its shape), sorted.
    pub fn differs(&self) -> String {
        let mut what: Vec<String> = self
            .deciding()
            .0
            .into_iter()
            .filter(|f| f.kind != FindingKind::Note)
            .map(finding_subject)
            .collect();
        what.sort_unstable();
        what.dedup();
        what.join("; ")
    }

    /// The row is owed a refined reading: it did not agree as exported and
    /// one of its files carries a sampled curve. `verdict` must be the
    /// as-exported one.
    pub fn wants_refined(&self) -> bool {
        self.verdict != Verdict::Agree && !self.recorded.is_analytic()
    }

    /// Judge the row a second time from a run on its refined files, and
    /// take the verdict that reading gives it.
    pub fn set_refined(
        &mut self,
        density: usize,
        stats: [Option<RefineStats>; 3],
        occt: Result<OcctBooleanReport, String>,
        occt_secs: f64,
    ) {
        let reading = RefinedReading::of(self, density, stats, occt, occt_secs);
        self.verdict = reading.row_verdict();
        self.refined = Some(reading);
        self.refined_note = None;
    }
}

/// Where the refined copy of a STEP file goes: beside it.
pub fn refined_path(step: &Path) -> PathBuf {
    step.with_extension("refined.step")
}

/// The files of one step with their sampled curves refined.
#[derive(Debug, Clone, PartialEq)]
pub struct RefinedFiles {
    /// The file to hand OCCT for each shape: the refined copy, or the file
    /// as exported where it has no sampled curve to refine.
    pub a: PathBuf,
    pub b: PathBuf,
    pub ours: Option<PathBuf>,
    /// What the refinement did to each, `[a, b, result]`.
    pub stats: [Option<RefineStats>; 3],
}

/// Refine the sampled curves of a step's STEP files
/// ([`crate::assay::step_refine`], `density` cubic pieces per chord), each
/// copy written beside its file ([`refined_path`]). `Err` when an operand
/// has no file, or a file cannot be read, refined or written.
pub fn refine_step_files(step: &RecordedStep, density: usize) -> Result<RefinedFiles, String> {
    let mut stats: [Option<RefineStats>; 3] = [None; 3];
    let mut refine = |slot: usize, path: &Path| -> Result<PathBuf, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let refined = refine_sampled_curves(&text, density)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        stats[slot] = Some(refined.stats);
        if refined.stats.refined == 0 {
            return Ok(path.to_path_buf());
        }
        let out = refined_path(path);
        std::fs::write(&out, refined.text)
            .map_err(|e| format!("cannot write {}: {e}", out.display()))?;
        Ok(out)
    };
    let a = refine(
        0,
        step.a_step.as_deref().ok_or("operand A has no STEP file")?,
    )?;
    let b = refine(
        1,
        step.b_step.as_deref().ok_or("operand B has no STEP file")?,
    )?;
    let ours = match &step.result_step {
        Some(p) => Some(refine(2, p)?),
        None => None,
    };
    Ok(RefinedFiles { a, b, ours, stats })
}

/// The measured sampling error of a row: how far OCCT's two measures of the
/// results moved, relatively, between the files as exported and the files
/// with their sampled curves refined. `None` where a reading has no number.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SamplingError {
    /// OCCT's measure of the kernel's result as read.
    pub kernel_result_volume: Option<f64>,
    pub kernel_result_area: Option<f64>,
    /// OCCT's measure of its own result (computed on the operands as read).
    pub occt_result_volume: Option<f64>,
    pub occt_result_area: Option<f64>,
}

/// The reading of a row with the sampling of its files removed (see the
/// module docs).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefinedReading {
    /// Cubic pieces written per exported chord.
    pub density: usize,
    /// The verdict of the reading as exported.
    pub raw_verdict: Verdict,
    /// What the refinement did to each file and the sampling error it
    /// measured there, `[a, b, result]`; `None` where there is no file.
    pub stats: [Option<RefineStats>; 3],
    /// [`judge`] on the refined files' run, at the same band.
    pub verdict: Verdict,
    pub findings: Vec<Finding>,
    pub diffs: Diffs,
    pub occt: Option<OcctBooleanReport>,
    pub occt_error: Option<String>,
    pub occt_secs: f64,
    pub sampling: SamplingError,
    /// Why this reading, though it may find nothing, does not make the row
    /// `AGREE_REFINED`:
    ///
    /// - every finding of the as-exported reading that sampling cannot
    ///   cause ([`sampling_can_cause`]), as it stood there; and
    /// - a file with a sampled curve outside what the refinement was
    ///   measured on — a chord beyond
    ///   [`MAX_SAGITTA_OVER_CHORD`], or a polyline that turns back on
    ///   itself (kind [`FindingKind::Refinement`]).
    ///
    /// They are part of what decides the row ([`ParityRow::deciding`]).
    #[serde(default)]
    pub withheld: Vec<Finding>,
    /// The largest sagitta of a chord, as a fraction of the chord, over the
    /// sampled curves of the row's files (`stats`); `None` when no file
    /// was refined.
    #[serde(default)]
    pub max_sagitta_over_chord: Option<f64>,
}

/// A finding of the as-exported reading that the chords of a sampled curve
/// can cause, so that a refined reading without it answers it:
///
/// - a result volume, area, or area per surface type outside the band — the
///   slivers between each chord and its curve;
/// - OCCT's checker rejecting OCCT's own result. OCCT computed that result
///   from operands whose faces, as read, meet along chords that lie on
///   neither face's surface between two samples; it carries the gap as edge
///   tolerance (3e-5 to 0.33 mm on the run's rows of this kind) and its
///   checker then rejects what the boolean built from them. The refined
///   reading runs the same boolean and the same checker on operands
///   without the gap, so the finding is tested again, not excused.
///
/// Everything else — a body count, a census of distinct surfaces, an empty
/// result, an operand or a result that OCCT read differently from what the
/// kernel wrote, a boolean OCCT could not run — is a difference of shape,
/// which a chord does not make: it stays on the row whatever the refined
/// reading finds.
pub fn sampling_can_cause(f: &Finding) -> bool {
    match f.kind {
        FindingKind::Note => true,
        FindingKind::Disagreement => f.text.starts_with("result "),
        FindingKind::OcctFailure => f
            .text
            .starts_with("OCCT's own checker rejects OCCT's result"),
        _ => false,
    }
}

impl RefinedReading {
    fn of(
        row: &ParityRow,
        density: usize,
        stats: [Option<RefineStats>; 3],
        occt: Result<OcctBooleanReport, String>,
        occt_secs: f64,
    ) -> Self {
        let mut j = judge(&row.recorded, &occt, REL_BAND);
        // A sample point that is not on its two surfaces is a defect of the
        // export, whatever else the row shows; a curve left as exported
        // still carries its sampling error.
        let slots = [
            (FindingKind::OperandExport, "operand A"),
            (FindingKind::OperandExport, "operand B"),
            (FindingKind::ResultExport, "kernel result"),
        ];
        let mut extra = Vec::new();
        for ((kind, name), s) in slots.iter().zip(&stats) {
            let Some(s) = s else { continue };
            if s.off_surface > 0 {
                extra.push(Finding {
                    kind: *kind,
                    text: format!(
                        "{name}: {} sampled curve(s) with a point off its faces' surfaces, by up to {:.3e} mm",
                        s.off_surface, s.max_residual
                    ),
                });
            }
            if s.unrefined > 0 {
                extra.push(Finding {
                    kind: FindingKind::Note,
                    text: format!(
                        "{name}: {} of {} sampled curve(s) left as exported (no curve of two \
                         distinct surfaces found along them)",
                        s.unrefined, s.curves
                    ),
                });
            }
        }
        if extra.iter().any(|f| f.kind != FindingKind::Note) && j.verdict == Verdict::Agree {
            j.verdict = Verdict::ExportMismatch;
        }
        j.findings.extend(extra);

        let mut withheld: Vec<Finding> = row
            .findings
            .iter()
            .filter(|f| !sampling_can_cause(f))
            .cloned()
            .collect();
        for ((_, name), s) in slots.iter().zip(&stats) {
            let Some(s) = s else { continue };
            if s.coarse > 0 {
                withheld.push(Finding {
                    kind: FindingKind::Refinement,
                    text: format!(
                        "{name}: {} sampled curve(s) with a chord whose sagitta is up to {:.4} \
                         of its length; the refinement was measured up to \
                         {MAX_SAGITTA_OVER_CHORD}",
                        s.coarse, s.max_sagitta_over_chord
                    ),
                });
            }
            if s.doubled_back > 0 {
                withheld.push(Finding {
                    kind: FindingKind::Refinement,
                    text: format!(
                        "{name}: {} sampled curve(s) whose polyline turns back on itself, \
                         left as exported",
                        s.doubled_back
                    ),
                });
            }
        }
        let max_sagitta_over_chord = stats
            .iter()
            .flatten()
            .filter(|s| s.curves > 0)
            .map(|s| s.max_sagitta_over_chord)
            .reduce(f64::max);

        let moved = |raw: Option<f64>, refined: Option<f64>| match (raw, refined) {
            (Some(x), Some(y)) => Some(rel_diff(x, y)),
            _ => None,
        };
        fn ours(r: Option<&OcctBooleanReport>) -> Option<&OcctMeasures> {
            r?.ours.as_ref()?.measures.as_ref()
        }
        fn result(r: Option<&OcctBooleanReport>) -> Option<&OcctMeasures> {
            r?.result.as_ref()
        }
        let (raw, refined) = (row.occt.as_ref(), occt.as_ref().ok());
        let sampling = SamplingError {
            kernel_result_volume: moved(
                ours(raw).and_then(|m| m.volume),
                ours(refined).and_then(|m| m.volume),
            ),
            kernel_result_area: moved(
                ours(raw).and_then(|m| m.area),
                ours(refined).and_then(|m| m.area),
            ),
            occt_result_volume: moved(
                result(raw).and_then(|m| m.volume),
                result(refined).and_then(|m| m.volume),
            ),
            occt_result_area: moved(
                result(raw).and_then(|m| m.area),
                result(refined).and_then(|m| m.area),
            ),
        };
        let (occt, occt_error) = match occt {
            Ok(r) => (Some(r), None),
            Err(e) => (None, Some(e)),
        };
        RefinedReading {
            density,
            raw_verdict: row.verdict,
            stats,
            verdict: j.verdict,
            findings: j.findings,
            diffs: j.diffs,
            occt,
            occt_error,
            occt_secs,
            sampling,
            withheld,
            max_sagitta_over_chord,
        }
    }

    /// The verdict of a row that carries this reading: `AGREE_REFINED` when
    /// it finds nothing and withholds nothing; the as-exported verdict when
    /// it finds nothing and something is withheld; its own otherwise.
    pub fn row_verdict(&self) -> Verdict {
        match self.verdict {
            Verdict::Agree if self.withheld.is_empty() => Verdict::AgreeRefined,
            Verdict::Agree => self.raw_verdict,
            other => other,
        }
    }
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
    #[serde(default)]
    pub agree_refined: usize,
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
                Verdict::AgreeRefined => &mut c.agree_refined,
                Verdict::Disagree => &mut c.disagree,
                Verdict::OcctFailed => &mut c.occt_failed,
                Verdict::ExportMismatch => &mut c.export_mismatch,
                Verdict::KernelError => &mut c.kernel_error,
            } += 1;
        }
        c
    }

    pub const fn total(&self) -> usize {
        self.agree
            + self.agree_refined
            + self.disagree
            + self.occt_failed
            + self.export_mismatch
            + self.kernel_error
    }

    /// Rows that are neither `AGREE` nor `AGREE_REFINED` — each one is owed
    /// an adjudication.
    pub const fn open(&self) -> usize {
        self.total() - self.agree - self.agree_refined
    }

    pub fn line(&self) -> String {
        format!(
            "{} AGREE / {} AGREE_REFINED / {} DISAGREE / {} OCCT_FAILED / {} EXPORT_MISMATCH / \
             {} KERNEL_ERROR over {} boolean steps",
            self.agree,
            self.agree_refined,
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

/// What one deciding finding compares, in a few words and without its
/// numbers: a result finding is its measure (`volume`, `area`, `cylinder
/// area`), an export finding names its shape, a refinement finding its
/// file.
fn finding_subject(f: &Finding) -> String {
    let head = f.text.split(':').next().unwrap_or(&f.text).trim();
    match f.kind {
        FindingKind::OperandExport | FindingKind::ResultExport => {
            let shape = head.trim_end_matches(" volume").trim_end_matches(" area");
            format!("export of {shape}")
        }
        FindingKind::Refinement => format!("refinement of {head}"),
        FindingKind::Disagreement if head.starts_with("result ") => head["result ".len()..]
            .split(',')
            .next()
            .unwrap_or_default()
            .trim()
            .to_string(),
        _ => head.to_string(),
    }
}

/// What differs on the rows that do not agree: each row's findings that
/// decide a verdict, reduced to what they compare ([`ParityRow::differs`]),
/// and how many rows show exactly that set. A row whose only differences are a volume and an area
/// reads differently from one whose body count differs; this is the table
/// that tells them apart.
pub fn finding_signatures(rows: &[ParityRow]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for r in rows.iter().filter(|r| !r.verdict.agrees()) {
        let key = format!("{}: {}", r.verdict.label(), r.differs());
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
    /// The rows that do not agree, held against the adjudication table.
    #[serde(default)]
    pub adjudication: Option<AdjudicationSummary>,
    /// Cases replayed since the run on another kernel ([`CaseRerun`]):
    /// their rows are that kernel's, every other row is `commit`'s.
    #[serde(default)]
    pub reruns: Vec<CaseRerun>,
    /// [`document_hash`] of each case's document as it was replayed, by
    /// case id: a case is the document, not the name. Empty in a report
    /// written before it was recorded.
    #[serde(default)]
    pub documents: BTreeMap<String, String>,
    pub rows: Vec<ParityRow>,
}

/// A fingerprint of a case's document (its `.waffle` JSON, or the text a
/// generator wrote): FNV-1a, 64 bits, as 16 hex digits. It tells one
/// document from another under one case id; it is not a secure hash.
pub fn document_hash(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// What one case's replay handed back, for [`ParityReport::replace_cases`].
#[derive(Debug, Clone, PartialEq)]
pub struct CaseReplay {
    pub case: String,
    /// The assay's category of the case on the replaying kernel.
    pub category: String,
    /// Why the replay says nothing of the kernel: the case did not load,
    /// its files could not be written, the worker was cut off or handed
    /// back no recording. A typed kernel error is NOT one of these — it is
    /// a category.
    pub failure: Option<String>,
    /// [`document_hash`] of the document that was replayed.
    pub document: Option<String>,
    pub rows: Vec<ParityRow>,
}

/// The category the assay gives a case whose booleans are compared.
pub const CORRECT: &str = "SUPPORTED_CORRECT";

/// One case of a finished run, replayed on the kernel of a later commit —
/// how a kernel fix is measured against a run without replaying its other
/// cases. The report's rows of the case are the rerun's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CaseRerun {
    pub case: String,
    pub suite: String,
    /// The commit whose kernel replayed the case.
    pub commit: String,
    /// The category the assay gave the case on that kernel
    /// (`Category::label`). Only a [`CORRECT`] case has rows: the booleans
    /// of any other are not compared.
    pub category: String,
    /// The rows the run held for the case, as `(step, verdict)`, and the
    /// rows it holds now.
    pub rows_in_run: Vec<(usize, Verdict)>,
    pub rows_now: Vec<(usize, Verdict)>,
}

impl CaseRerun {
    /// `X: SUPPORTED_CORRECT at 1a2b3c4d; rows 0 DISAGREE, 1 AGREE → 0 AGREE, 1 AGREE`.
    pub fn line(&self) -> String {
        let rows = |v: &[(usize, Verdict)]| {
            if v.is_empty() {
                "none".to_string()
            } else {
                v.iter()
                    .map(|(step, verdict)| format!("{step} {}", verdict.label()))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        };
        format!(
            "{}: {} at {}; rows {} → {}",
            self.case,
            self.category,
            self.commit,
            rows(&self.rows_in_run),
            rows(&self.rows_now)
        )
    }
}

impl ParityReport {
    /// Take the replays of some cases into the report
    /// ([`Self::replace_case`] for each), all of them or none: `Err`, and
    /// the report as it was, when
    ///
    /// - a replay failed ([`CaseReplay::failure`]) — a case that did not
    ///   load has no rows for the same reason a case the kernel refuses
    ///   has none, and must not be read as one;
    /// - a replay names no document, or a document other than the one the
    ///   report recorded for the case;
    /// - [`Self::replace_case`] refuses one.
    ///
    /// The document of each replayed case is recorded.
    pub fn replace_cases(&mut self, commit: &str, replays: Vec<CaseReplay>) -> Result<(), String> {
        let mut next = self.clone();
        for r in replays {
            if let Some(why) = &r.failure {
                return Err(format!(
                    "{}: the replay failed, which says nothing of the kernel: {why}",
                    r.case
                ));
            }
            let Some(document) = r.document else {
                return Err(format!("{}: the replay names no document", r.case));
            };
            if let Some(was) = next.documents.get(&r.case) {
                if *was != document {
                    return Err(format!(
                        "{}: the document replayed ({document}) is not the one the report \
                         holds rows of ({was}); run its suite again",
                        r.case
                    ));
                }
            }
            next.replace_case(&r.case, commit, &r.category, r.rows)?;
            next.documents.insert(r.case, document);
        }
        *self = next;
        Ok(())
    }

    /// Put the rows of one replayed case in place of the rows the report
    /// holds for it, and bring the suite's counts and the report's totals,
    /// distributions and coverage with them (`adjudication` is the
    /// caller's to apply). `rows` must be empty unless `category` is
    /// [`CORRECT`].
    ///
    /// The report keeps no category per case, so the case must be one whose
    /// category in the report is known: one it holds rows for (it was
    /// CORRECT) or one already replayed. `Err` otherwise — a case the run
    /// did not find CORRECT, or one with no boolean, is measured by running
    /// its suite again.
    pub fn replace_case(
        &mut self,
        case: &str,
        commit: &str,
        category: &str,
        rows: Vec<ParityRow>,
    ) -> Result<&CaseRerun, String> {
        if category != CORRECT && !rows.is_empty() {
            return Err(format!("{case}: {category}, with rows to compare"));
        }
        if let Some(other) = rows.iter().find(|r| r.case_id != case) {
            return Err(format!("{case}: handed a row of {}", other.case_id));
        }
        let earlier = self.reruns.iter().position(|r| r.case == case);
        let held: Vec<&ParityRow> = self.rows.iter().filter(|r| r.case_id == case).collect();
        let (suite, was, rows_in_run) = match (earlier, held.first()) {
            (Some(i), _) => {
                let e = &self.reruns[i];
                (e.suite.clone(), e.category.clone(), e.rows_in_run.clone())
            }
            (None, Some(first)) => (
                first.suite.clone(),
                CORRECT.to_string(),
                held.iter().map(|r| (r.recorded.step, r.verdict)).collect(),
            ),
            (None, None) => {
                return Err(format!(
                    "{case}: the report holds no row of it, so its category in the run is not \
                     known; run its suite again"
                ))
            }
        };
        let summary = self
            .suites
            .iter_mut()
            .find(|s| s.name == suite)
            .ok_or_else(|| format!("{case}: the report has no suite {suite}"))?;
        let had_no_boolean = was == CORRECT && held.is_empty();
        let has_no_boolean = category == CORRECT && rows.is_empty();

        let at = self
            .rows
            .iter()
            .position(|r| r.case_id == case)
            .unwrap_or(self.rows.len());
        let rows_now = rows.iter().map(|r| (r.recorded.step, r.verdict)).collect();
        self.rows.retain(|r| r.case_id != case);
        let at = at.min(self.rows.len());
        self.rows.splice(
            at..at,
            rows.into_iter().map(|mut r| {
                r.suite.clone_from(&suite);
                r
            }),
        );

        if was != category {
            match summary.categories.get_mut(&was) {
                Some(n) if *n > 0 => *n -= 1,
                _ => return Err(format!("{case}: suite {suite} counts no {was} case")),
            }
            summary.categories.retain(|_, n| *n > 0);
            *summary.categories.entry(category.to_string()).or_insert(0) += 1;
            summary.correct_cases = summary.correct_cases + usize::from(category == CORRECT)
                - usize::from(was == CORRECT);
        }
        summary.correct_cases_without_boolean = summary.correct_cases_without_boolean
            + usize::from(has_no_boolean)
            - usize::from(had_no_boolean);
        summary.counts = VerdictCounts::of(self.rows.iter().filter(|r| r.suite == suite));
        self.totals = VerdictCounts::of(&self.rows);
        self.distributions = distributions(&self.rows, self.band);
        self.coverage = Coverage::of(&self.rows);

        let rerun = CaseRerun {
            case: case.to_string(),
            suite,
            commit: commit.to_string(),
            category: category.to_string(),
            rows_in_run,
            rows_now,
        };
        let i = match earlier {
            Some(i) => {
                self.reruns[i] = rerun;
                i
            }
            None => {
                self.reruns.push(rerun);
                self.reruns.len() - 1
            }
        };
        Ok(&self.reruns[i])
    }
}

// ── Adjudication ────────────────────────────────────────────────────────────

/// A written verdict on a row that does not agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AdjudicatedAs {
    /// The kernel's result is wrong.
    KernelWrong,
    /// OCCT's result, or OCCT's measure of a result, is wrong.
    OcctWrong,
    /// OCCT's own checker rejects OCCT's result.
    OcctInvalidResult,
    /// The kernel's STEP export misstates the shape.
    Export,
    /// The comparison is what is wrong, and the harness cannot yet make it
    /// right.
    Comparison,
    /// Looked at and not decided: still owed a verdict.
    Open,
}

impl AdjudicatedAs {
    pub const fn label(self) -> &'static str {
        match self {
            AdjudicatedAs::KernelWrong => "KERNEL_WRONG",
            AdjudicatedAs::OcctWrong => "OCCT_WRONG",
            AdjudicatedAs::OcctInvalidResult => "OCCT_INVALID_RESULT",
            AdjudicatedAs::Export => "EXPORT",
            AdjudicatedAs::Comparison => "COMPARISON",
            AdjudicatedAs::Open => "OPEN",
        }
    }
}

/// One shape as one party measured it, in absolute terms (metres).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShapePrint {
    pub solids: usize,
    pub volume: Option<f64>,
    pub area: Option<f64>,
    /// Area per surface type as OCCT integrates it; `None` for the kernel's
    /// own measures. The kernel's per-type areas are its face signatures —
    /// a curved face's is the area of its mesh — and a mesh is not the
    /// shape: a change of tessellation would move one and no result.
    pub area_by_type: Option<AreaCensus>,
    pub faces_by_type: FaceCensus,
    /// Distinct surfaces per type; `None` where the party does not count
    /// them (the kernel's own measures).
    pub surfaces_by_type: Option<FaceCensus>,
    /// OCCT's checker on the shape; `None` for the kernel's own measures.
    pub valid: Option<bool>,
}

impl ShapePrint {
    pub fn of_kernel(m: &KernelMeasures) -> Self {
        ShapePrint {
            solids: m.solids,
            volume: m.volume,
            area: m.area,
            area_by_type: None,
            faces_by_type: m.faces_by_type,
            surfaces_by_type: None,
            valid: None,
        }
    }

    /// The kernel's empty result: no body, and exactly no volume and no
    /// area.
    pub fn empty() -> Self {
        ShapePrint {
            solids: 0,
            volume: Some(0.0),
            area: Some(0.0),
            area_by_type: None,
            faces_by_type: FaceCensus::default(),
            surfaces_by_type: None,
            valid: None,
        }
    }

    pub fn of_occt(m: &OcctMeasures) -> Self {
        ShapePrint {
            solids: m.solids,
            volume: m.volume,
            area: m.area,
            area_by_type: m.area_by_type,
            faces_by_type: m.faces_by_type,
            surfaces_by_type: Some(m.surfaces_by_type),
            valid: Some(m.valid),
        }
    }

    /// `Err(what changed)` when `now` is not this shape: a count that
    /// differs, or a measure that moved by more than [`REL_BAND`].
    pub fn matches(&self, now: &ShapePrint) -> Result<(), String> {
        if self.solids != now.solids {
            return Err(format!("solids were {}, are {}", self.solids, now.solids));
        }
        if self.faces_by_type != now.faces_by_type {
            return Err(format!(
                "faces per type were {}, are {}",
                census_text(&self.faces_by_type),
                census_text(&now.faces_by_type)
            ));
        }
        if self.surfaces_by_type != now.surfaces_by_type {
            let text =
                |c: &Option<FaceCensus>| c.as_ref().map_or("not counted".to_string(), census_text);
            return Err(format!(
                "distinct surfaces per type were {}, are {}",
                text(&self.surfaces_by_type),
                text(&now.surfaces_by_type)
            ));
        }
        if self.valid != now.valid {
            return Err(format!(
                "OCCT's checker said {:?}, says {:?}",
                self.valid, now.valid
            ));
        }
        let measure = |name: &str, was: Option<f64>, is: Option<f64>| match (was, is) {
            (None, None) => Ok(()),
            (Some(x), Some(y)) if rel_diff(x, y) <= REL_BAND => Ok(()),
            (Some(x), Some(y)) => Err(format!(
                "{name} was {x:.9e}, is {y:.9e} (moved by {:.3e}, held to {REL_BAND:.0e})",
                rel_diff(x, y)
            )),
            (Some(x), None) => Err(format!("{name} was {x:.9e}, is not measured")),
            (None, Some(y)) => Err(format!("{name} was not measured, is {y:.9e}")),
        };
        measure("volume", self.volume, now.volume)?;
        measure("area", self.area, now.area)?;
        match (&self.area_by_type, &now.area_by_type) {
            (None, None) => Ok(()),
            (Some(was), Some(is)) => {
                was.entries()
                    .iter()
                    .zip(is.entries())
                    .try_for_each(|((label, x), (_, y))| {
                        measure(&format!("{label} area"), Some(*x), Some(y))
                    })
            }
            (Some(_), None) => Err("area per type was measured, is not".to_string()),
            (None, Some(_)) => Err("area per type was not measured, is".to_string()),
        }
    }
}

/// What a row measured when its verdict was written. An adjudication is of
/// these two results of these two operands: when either result is another
/// shape, it is of another row.
///
/// Each side is recorded in absolute terms and held at [`REL_BAND`], the
/// band the comparison itself uses — not the DIFFERENCE between the sides.
/// A difference of 1e-3 held to a hundredth of itself lets either result
/// move by 1e-5 of its volume unnoticed, and on a row adjudicated as OCCT's
/// error OCCT is no oracle: the entry is the only thing holding the
/// kernel's result. Both kernels are deterministic and the refinement
/// writes the same bytes every time, so a repeated run reproduces each
/// number far inside the band.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fingerprint {
    pub verdict: Verdict,
    /// [`ParityRow::differs`].
    pub differs: String,
    /// The kernel's own measures of operand A and operand B: its counts,
    /// and its exact volume and area where it has them.
    pub operands: [ShapePrint; 2],
    /// The kernel's own measures of its result: [`ShapePrint::empty`] for
    /// an empty result, `None` when the boolean returned an error.
    pub kernel_result: Option<ShapePrint>,
    /// The deciding reading (the refined one where there is one), each
    /// `None` where OCCT gave no measures: the operands and the kernel's
    /// result as OCCT read the kernel's files, and OCCT's own result.
    pub operands_as_read: [Option<ShapePrint>; 2],
    pub kernel_result_as_read: Option<ShapePrint>,
    pub occt_result: Option<ShapePrint>,
}

impl Fingerprint {
    pub fn of(row: &ParityRow) -> Self {
        let occt = row.deciding_occt();
        let read = |shape: Option<&OcctShape>| {
            shape
                .and_then(|s| s.measures.as_ref())
                .map(ShapePrint::of_occt)
        };
        Fingerprint {
            verdict: row.verdict,
            differs: row.differs(),
            operands: [
                ShapePrint::of_kernel(&row.recorded.a),
                ShapePrint::of_kernel(&row.recorded.b),
            ],
            kernel_result: match &row.recorded.result {
                KernelResult::Solids { measures } => Some(ShapePrint::of_kernel(measures)),
                KernelResult::Empty => Some(ShapePrint::empty()),
                KernelResult::Error { .. } => None,
            },
            operands_as_read: [read(occt.map(|r| &r.a)), read(occt.map(|r| &r.b))],
            kernel_result_as_read: read(occt.and_then(|r| r.ours.as_ref())),
            occt_result: occt
                .and_then(|r| r.result.as_ref())
                .map(ShapePrint::of_occt),
        }
    }

    /// `Err` when nothing in this fingerprint measures the kernel's result:
    /// the kernel has no exact volume or area of it and OCCT gave none of
    /// its reading of it (the kernel returned an error, the result was not
    /// exported, OCCT could not read or measure it). Such a fingerprint
    /// holds the result to its counts at most, and an entry made of it
    /// would count whatever the kernel returned next.
    pub fn holds_kernel_result(&self) -> Result<(), String> {
        let measured = |p: &ShapePrint| p.volume.is_some() || p.area.is_some();
        let own = self.kernel_result.as_ref().is_some_and(measured);
        let read = self.kernel_result_as_read.as_ref().is_some_and(measured);
        if own || read {
            Ok(())
        } else {
            Err(
                "nothing holds the kernel's result: no exact kernel volume or area of it, and \
                 none of OCCT's reading of it"
                    .to_string(),
            )
        }
    }

    /// `Err(what changed)` when `now` is not the measurement this records,
    /// or when either of the two does not hold the kernel's result
    /// ([`Self::holds_kernel_result`]).
    pub fn matches(&self, now: &Fingerprint) -> Result<(), String> {
        self.holds_kernel_result()
            .map_err(|e| format!("as recorded, {e}"))?;
        now.holds_kernel_result()?;
        if self.verdict != now.verdict {
            return Err(format!(
                "verdict was {}, is {}",
                self.verdict.label(),
                now.verdict.label()
            ));
        }
        if self.differs != now.differs {
            return Err(format!(
                "what differs was `{}`, is `{}`",
                self.differs, now.differs
            ));
        }
        let side = |name: &str, was: Option<&ShapePrint>, is: Option<&ShapePrint>| match (was, is) {
            (None, None) => Ok(()),
            (Some(was), Some(is)) => was.matches(is).map_err(|e| format!("{name}: {e}")),
            (Some(_), None) => Err(format!("{name}: was measured, is not")),
            (None, Some(_)) => Err(format!("{name}: was not measured, is")),
        };
        side(
            "operand A, the kernel's own measures",
            Some(&self.operands[0]),
            Some(&now.operands[0]),
        )?;
        side(
            "operand B, the kernel's own measures",
            Some(&self.operands[1]),
            Some(&now.operands[1]),
        )?;
        side(
            "the kernel's result, its own measures",
            self.kernel_result.as_ref(),
            now.kernel_result.as_ref(),
        )?;
        side(
            "operand A as OCCT reads it",
            self.operands_as_read[0].as_ref(),
            now.operands_as_read[0].as_ref(),
        )?;
        side(
            "operand B as OCCT reads it",
            self.operands_as_read[1].as_ref(),
            now.operands_as_read[1].as_ref(),
        )?;
        side(
            "the kernel's result as OCCT reads it",
            self.kernel_result_as_read.as_ref(),
            now.kernel_result_as_read.as_ref(),
        )?;
        side(
            "OCCT's result",
            self.occt_result.as_ref(),
            now.occt_result.as_ref(),
        )
    }
}

/// One entry of the table.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Adjudication {
    pub case: String,
    pub step: usize,
    pub verdict: AdjudicatedAs,
    /// The row as it measured when this was written.
    pub measured: Fingerprint,
    /// The verdict in a sentence; the evidence is in
    /// `docs/occt_parity_adjudication.md`.
    pub note: String,
}

impl Adjudication {
    pub fn key(&self) -> String {
        format!("{}#{}", self.case, self.step)
    }
}

/// `crates/test-harness/corpora/occt_parity_adjudications.json`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AdjudicationTable {
    /// What the file is, for whoever opens it.
    #[serde(default)]
    pub about: String,
    pub rows: Vec<Adjudication>,
}

impl AdjudicationTable {
    /// Parse the table; a row named twice is an error.
    pub fn parse(json: &str) -> Result<Self, String> {
        let table: AdjudicationTable = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let mut seen = std::collections::BTreeSet::new();
        for a in &table.rows {
            if !seen.insert(a.key()) {
                return Err(format!("{} is adjudicated twice", a.key()));
            }
        }
        Ok(table)
    }
}

/// A report's rows held against the table.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AdjudicationSummary {
    /// Rows that do not agree.
    pub rows: usize,
    /// THE GATE'S FIGURE (kernel 1.0 gate 1.4, target 0): rows that do not
    /// agree and are not accounted for as something other than the kernel
    /// — `not_adjudicated` plus the rows adjudicated `KERNEL_WRONG` or
    /// `EXPORT`. A written verdict that the kernel is wrong is a known
    /// defect, not a pass.
    #[serde(default)]
    pub outstanding: usize,
    /// Of the rows that do not agree, those with an entry that still
    /// records what the row measures, per written verdict (`OPEN` entries
    /// are not among them).
    pub adjudicated: BTreeMap<String, usize>,
    /// Rows adjudicated `KERNEL_WRONG`, and rows adjudicated `EXPORT`: the
    /// kernel's, still to fix.
    #[serde(default)]
    pub kernel_wrong: Vec<String>,
    #[serde(default)]
    pub export: Vec<String>,
    /// Rows still owed a verdict: `unlisted` + `open` + `stale`.
    pub not_adjudicated: usize,
    /// Rows with no entry.
    pub unlisted: Vec<String>,
    /// Rows whose entry says `OPEN`.
    pub open: Vec<String>,
    /// Rows whose entry was written against other measured values, with
    /// what changed.
    pub stale: Vec<String>,
    /// Entries whose row now agrees: to delete.
    pub obsolete: Vec<String>,
    /// Entries whose row is not in the report (its case was not run, or is
    /// no longer CORRECT).
    pub absent: Vec<String>,
}

impl AdjudicationSummary {
    pub fn line(&self) -> String {
        let by: Vec<String> = self
            .adjudicated
            .iter()
            .map(|(k, n)| format!("{n} {k}"))
            .collect();
        format!(
            "{} outstanding of {} rows that do not agree: {} not adjudicated ({} unlisted, {} \
             OPEN, {} stale), {} KERNEL_WRONG, {} EXPORT; adjudicated: {}; table entries \
             obsolete {} / absent {}",
            self.outstanding,
            self.rows,
            self.not_adjudicated,
            self.unlisted.len(),
            self.open.len(),
            self.stale.len(),
            self.kernel_wrong.len(),
            self.export.len(),
            if by.is_empty() {
                "none".to_string()
            } else {
                by.join(", ")
            },
            self.obsolete.len(),
            self.absent.len()
        )
    }
}

/// Hold `rows` against `table` (see [`AdjudicationSummary`]).
pub fn adjudicate(rows: &[ParityRow], table: &AdjudicationTable) -> AdjudicationSummary {
    let entries: BTreeMap<String, &Adjudication> =
        table.rows.iter().map(|a| (a.key(), a)).collect();
    let mut s = AdjudicationSummary::default();
    let mut met = std::collections::BTreeSet::new();
    for r in rows {
        let key = r.key();
        let entry = entries.get(&key);
        if entry.is_some() {
            met.insert(key.clone());
        }
        if r.verdict.agrees() {
            if entry.is_some() {
                s.obsolete.push(key);
            }
            continue;
        }
        s.rows += 1;
        match entry {
            None => s.unlisted.push(key),
            Some(a) => match a.measured.matches(&Fingerprint::of(r)) {
                Err(why) => s.stale.push(format!("{key}: {why}")),
                Ok(()) if a.verdict == AdjudicatedAs::Open => s.open.push(key),
                Ok(()) => {
                    *s.adjudicated
                        .entry(a.verdict.label().to_string())
                        .or_insert(0) += 1;
                    match a.verdict {
                        AdjudicatedAs::KernelWrong => s.kernel_wrong.push(key),
                        AdjudicatedAs::Export => s.export.push(key),
                        _ => {}
                    }
                }
            },
        }
    }
    s.absent = entries
        .keys()
        .filter(|k| !met.contains(*k))
        .cloned()
        .collect();
    s.not_adjudicated = s.unlisted.len() + s.open.len() + s.stale.len();
    s.outstanding = s.not_adjudicated + s.kernel_wrong.len() + s.export.len();
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::occt_sidecar::OcctBooleanStatus;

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
            file_census: [None; 3],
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
        assert_eq!(verdict(&step(), r.clone()).verdict, Verdict::Disagree);
        // What differs is named without the numbers of either result.
        let differs = row_of(step(), r).differs();
        assert!(differs.contains("OCCT's result is empty"), "{differs}");
        assert!(!differs.contains(|c: char| c.is_ascii_digit()), "{differs}");
        let mut r = report();
        r.ours = None;
        assert_eq!(row_of(s, r).differs(), "the kernel's result is empty");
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
                refined: None,
                refined_note: None,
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
                ("DISAGREE: area; plane area".to_string(), 1),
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
                refined: None,
                refined_note: None,
                occt_error: None,
                occt_secs: 0.0,
            }
        };
        let rows = vec![
            row([0, 0, 0], Verdict::Agree),
            row([0, 0, 4], Verdict::Disagree),
            row([0, 0, 4], Verdict::AgreeRefined),
        ];
        let c = VerdictCounts::of(&rows);
        assert_eq!(
            (c.agree, c.agree_refined, c.disagree, c.total(), c.open()),
            (1, 1, 1, 3, 1)
        );
        // A report written before `AGREE_REFINED` existed still reads.
        let old: VerdictCounts = serde_json::from_str(
            r#"{"agree":3,"disagree":2,"occt_failed":1,"export_mismatch":0,"kernel_error":0}"#,
        )
        .unwrap();
        assert_eq!((old.agree_refined, old.total(), old.open()), (0, 6, 3));
        assert_eq!(
            Coverage::of(&rows),
            Coverage {
                rows_without_kernel_result_volume: 0,
                rows_without_kernel_result_area: 0,
                rows_with_sampled_curves: 2,
                disagree_rows_with_sampled_curves: 1,
            }
        );
        let d = distributions(&rows, REL_BAND);
        assert_eq!(d["result volume: kernel vs OCCT/analytic"].n, 1);
        assert_eq!(d["result volume: kernel vs OCCT/sampled"].n, 2);
        // Per shape: 7 shapes without a sampled curve, 2 with.
        assert_eq!(d["export volume: kernel vs OCCT as read/analytic"].n, 7);
        assert_eq!(d["export volume: kernel vs OCCT as read/sampled"].n, 2);
    }

    fn census(plane: usize, cylinder: usize, torus: usize) -> FaceCensus {
        FaceCensus {
            plane,
            cylinder,
            torus,
            ..FaceCensus::default()
        }
    }

    /// A file of `faces` on `surfaces` distinct surfaces, `seamless` of its
    /// faces closed around their surface with no seam edge.
    fn file(faces: FaceCensus, surfaces: FaceCensus, seamless: FaceCensus) -> FileCensus {
        FileCensus {
            solids: 1,
            faces_by_type: faces,
            surfaces_by_type: surfaces,
            seamless_by_type: seamless,
        }
    }

    #[test]
    fn a_face_the_reader_split_at_a_seam_is_told_from_a_lost_or_added_face() {
        // One seamless cylinder band read as two halves on the one surface.
        let band = file(census(2, 1, 0), census(2, 1, 0), census(0, 1, 0));
        assert!(reader_split_only(
            &census(2, 1, 0),
            &band,
            &census(2, 2, 0),
            &census(2, 1, 0)
        ));
        // Four faces on two cylinders, one of them seamless and split.
        let four = file(census(6, 4, 0), census(6, 2, 0), census(0, 1, 0));
        assert!(reader_split_only(
            &census(6, 4, 0),
            &four,
            &census(6, 5, 0),
            &census(6, 2, 0)
        ));
        // ... and not two of them: the file has one face to cut.
        assert!(!reader_split_only(
            &census(6, 4, 0),
            &four,
            &census(6, 6, 0),
            &census(6, 2, 0)
        ));
        // A torus has two seams: one face can come back as four.
        let torus = file(census(0, 0, 1), census(0, 0, 1), census(0, 0, 1));
        assert!(reader_split_only(
            &census(0, 0, 1),
            &torus,
            &census(0, 0, 4),
            &census(0, 0, 1)
        ));
        assert!(!reader_split_only(
            &census(0, 0, 1),
            &torus,
            &census(0, 0, 5),
            &census(0, 0, 1)
        ));
        // Not a split: more pieces than a seam cut makes, a face lost, a
        // plane involved.
        assert!(!reader_split_only(
            &census(2, 1, 0),
            &band,
            &census(2, 3, 0),
            &census(2, 1, 0)
        ));
        let two = file(census(2, 2, 0), census(2, 1, 0), census(0, 2, 0));
        assert!(!reader_split_only(
            &census(2, 2, 0),
            &two,
            &census(2, 1, 0),
            &census(2, 1, 0)
        ));
        assert!(!reader_split_only(
            &census(2, 1, 0),
            &band,
            &census(3, 2, 0),
            &census(3, 1, 0)
        ));
    }

    #[test]
    fn a_split_makes_no_surface_and_needs_a_face_with_no_seam() {
        // Two faces on ONE cylinder read as three faces on TWO cylinders:
        // three is within two cuts, and two surfaces within two faces —
        // but the file has one surface, and a cut makes none.
        let two_on_one = file(census(2, 2, 0), census(2, 1, 0), census(0, 2, 0));
        assert!(!reader_split_only(
            &census(2, 2, 0),
            &two_on_one,
            &census(2, 3, 0),
            &census(2, 2, 0)
        ));
        // On the one surface it is a split of one of the two.
        assert!(reader_split_only(
            &census(2, 2, 0),
            &two_on_one,
            &census(2, 3, 0),
            &census(2, 1, 0)
        ));
        // A surface as read that the file does not have, or one of the
        // file's missing, on any type.
        let band = file(census(2, 1, 0), census(2, 1, 0), census(0, 1, 0));
        assert!(!reader_split_only(
            &census(2, 1, 0),
            &band,
            &census(2, 2, 0),
            &census(2, 2, 0)
        ));
        assert!(!reader_split_only(
            &census(2, 1, 0),
            &band,
            &census(2, 2, 0),
            &census(1, 1, 0)
        ));
        // Every face of the type has a seam edge: nothing for a reader to
        // cut, so one face more is not a split.
        let seamed = file(census(2, 1, 0), census(2, 1, 0), census(0, 0, 0));
        assert!(!reader_split_only(
            &census(2, 1, 0),
            &seamed,
            &census(2, 2, 0),
            &census(2, 1, 0)
        ));
        // The file does not hold the faces the kernel counted.
        assert!(!reader_split_only(
            &census(2, 2, 0),
            &band,
            &census(2, 2, 0),
            &census(2, 1, 0)
        ));
    }

    #[test]
    fn a_reader_split_is_noted_and_another_census_difference_is_a_mismatch() {
        let with_cylinder = |m: &mut OcctMeasures, faces: usize, surfaces: usize| {
            m.faces_by_type.cylinder = faces;
            m.surfaces_by_type.cylinder = surfaces;
        };
        // Operand A: six planes and a seamless cylinder band, read as two
        // halves.
        let mut s = step();
        s.a.faces_by_type.cylinder = 1;
        s.file_census[0] = Some(file(census(6, 1, 0), census(6, 1, 0), census(0, 1, 0)));
        let mut r = report();
        with_cylinder(r.a.measures.as_mut().unwrap(), 2, 1);
        let j = verdict(&s, r.clone());
        assert_eq!(j.verdict, Verdict::Agree, "{:?}", j.findings);
        assert_eq!(j.findings.len(), 1);
        assert_eq!(j.findings[0].kind, FindingKind::Note);
        assert!(j.findings[0].text.contains("split a periodic face"));

        // Three faces read from one: not a seam cut.
        let mut three = report();
        with_cylinder(three.a.measures.as_mut().unwrap(), 3, 1);
        let j = verdict(&s, three);
        assert_eq!(j.verdict, Verdict::ExportMismatch);
        assert!(j.findings[0]
            .text
            .starts_with("operand A: faces per type exported"));

        // Without the file's own census nothing says the face had no seam:
        // the difference stands.
        s.file_census[0] = None;
        assert_eq!(verdict(&s, r.clone()).verdict, Verdict::ExportMismatch);
        // The band has a seam edge in the file: the reader had nothing to
        // cut.
        s.file_census[0] = Some(file(census(6, 1, 0), census(6, 1, 0), census(0, 0, 0)));
        assert_eq!(verdict(&s, r).verdict, Verdict::ExportMismatch);
    }

    fn row_of(s: RecordedStep, r: OcctBooleanReport) -> ParityRow {
        let j = verdict(&s, r.clone());
        ParityRow {
            suite: "t".to_string(),
            case_id: "c".to_string(),
            verdict: j.verdict,
            findings: j.findings,
            diffs: j.diffs,
            recorded: s,
            occt: Some(r),
            occt_error: None,
            occt_secs: 0.0,
            evidence: None,
            evidence_note: None,
            refined: None,
            refined_note: None,
        }
    }

    /// A step whose result carries sampled curves and has no exact kernel
    /// measure, read through chords: OCCT's result 3e-4 above the kernel's
    /// result as read.
    fn sampled_row() -> ParityRow {
        let mut s = step();
        s.sampled_curves = [0, 0, 4];
        let KernelResult::Solids { measures } = &mut s.result else {
            unreachable!()
        };
        measures.volume = None;
        measures.unmeasured = vec!["volume".to_string()];
        let mut r = report();
        r.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + 3e-4));
        row_of(s, r)
    }

    fn stats(curves: usize) -> Option<RefineStats> {
        Some(RefineStats {
            curves,
            refined: curves,
            max_sagitta_over_chord: if curves > 0 { 0.012 } else { 0.0 },
            ..RefineStats::default()
        })
    }

    /// OCCT's report of a run on refined files in which both results read
    /// `volume`.
    fn refined_to(volume: f64) -> OcctBooleanReport {
        let mut r = report();
        r.result.as_mut().unwrap().volume = Some(volume);
        r.ours.as_mut().unwrap().measures.as_mut().unwrap().volume = Some(volume);
        r
    }

    #[test]
    fn a_row_that_agrees_once_its_curves_are_refined_is_agree_refined() {
        let mut row = sampled_row();
        assert_eq!(row.verdict, Verdict::Disagree);
        assert!(row.wants_refined());
        // Refined, both readings land on one value, 1e-4 above the raw
        // reading of the kernel's result.
        let refined = refined_to(875e-9 * (1.0 + 1e-4));
        row.set_refined(2, [stats(0), stats(0), stats(4)], Ok(refined), 1.0);
        assert_eq!(row.verdict, Verdict::AgreeRefined);
        let reading = row.refined.as_ref().unwrap();
        assert_eq!(
            (reading.raw_verdict, reading.verdict),
            (Verdict::Disagree, Verdict::Agree)
        );
        assert!(reading.withheld.is_empty());
        assert_eq!(reading.max_sagitta_over_chord, Some(0.012));
        // The measured sampling error: each reading against itself.
        let e = reading.sampling;
        assert!((e.kernel_result_volume.unwrap() - 1e-4).abs() < 1e-6);
        assert!((e.occt_result_volume.unwrap() - 2e-4).abs() < 1e-6);
        assert_eq!(e.kernel_result_area, Some(0.0));
        // The as-exported reading stays on the row.
        assert!((row.diffs.result_volume_as_read.unwrap() - 3e-4).abs() < 1e-6);
        assert_eq!(row.differs(), "");

        // A row that agrees as exported, or carries no sampled curve, is
        // not read a second time.
        assert!(!row_of(step(), report()).wants_refined());
        let mut analytic = sampled_row();
        analytic.recorded.sampled_curves = [0, 0, 0];
        assert!(!analytic.wants_refined());
    }

    #[test]
    fn a_refined_reading_that_still_differs_or_fails_decides_the_row() {
        // Still 5e-5 apart with the sampling gone: a disagreement.
        let mut row = sampled_row();
        let mut refined = report();
        refined.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + 5e-5));
        row.set_refined(2, [stats(0), stats(0), stats(4)], Ok(refined), 1.0);
        assert_eq!(row.verdict, Verdict::Disagree);
        assert_eq!(row.differs(), "volume");
        assert!((row.deciding().1.result_volume_as_read.unwrap() - 5e-5).abs() < 1e-7);

        // OCCT gives no report on the refined files.
        let mut row = sampled_row();
        row.set_refined(2, [None; 3], Err("timed out".to_string()), 1.0);
        assert_eq!(row.verdict, Verdict::OcctFailed);
        let reading = row.refined.as_ref().unwrap();
        assert_eq!(reading.sampling.occt_result_volume, None);
        assert_eq!(reading.max_sagitta_over_chord, None);

        // A sample point off its surfaces is an export finding even when
        // the measures agree; a curve left as exported is a note.
        let mut row = sampled_row();
        let off = Some(RefineStats {
            curves: 4,
            refined: 2,
            off_surface: 1,
            unrefined: 1,
            max_residual: 2e-3,
            ..RefineStats::default()
        });
        row.set_refined(2, [stats(0), stats(0), off], Ok(report()), 1.0);
        assert_eq!(row.verdict, Verdict::ExportMismatch);
        let reading = row.refined.as_ref().unwrap();
        assert!(reading
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::ResultExport && f.text.contains("off its faces")));
        assert!(reading
            .findings
            .iter()
            .any(|f| f.kind == FindingKind::Note && f.text.contains("left as exported")));
        assert_eq!(row.differs(), "export of kernel result");
    }

    #[test]
    fn a_difference_of_shape_as_exported_is_not_forgiven_by_a_clean_refined_reading() {
        let clean = || refined_to(875e-9 * (1.0 + 1e-4));
        let refine = |mut row: ParityRow| {
            row.set_refined(4, [stats(0), stats(0), stats(4)], Ok(clean()), 1.0);
            row
        };
        // As exported OCCT's result has two bodies for the kernel's one —
        // and the refined run, as given here, finds nothing at all.
        let mut bodies = sampled_row();
        bodies
            .occt
            .as_mut()
            .unwrap()
            .result
            .as_mut()
            .unwrap()
            .solids = 2;
        let j = judge(
            &bodies.recorded,
            &Ok(bodies.occt.clone().unwrap()),
            REL_BAND,
        );
        (bodies.verdict, bodies.findings) = (j.verdict, j.findings);
        assert_eq!(bodies.differs(), "bodies; volume");
        let row = refine(bodies);
        let reading = row.refined.as_ref().unwrap();
        assert_eq!(reading.verdict, Verdict::Agree);
        assert_eq!(row.verdict, Verdict::Disagree, "the as-exported verdict");
        assert_eq!(reading.withheld.len(), 1);
        assert!(reading.withheld[0]
            .text
            .starts_with("bodies: kernel 1, OCCT 2"));
        // The volume difference is answered by the refined reading; the
        // body count is what the row still shows.
        assert_eq!(row.differs(), "bodies");

        // The census of distinct surfaces, likewise.
        let mut census = sampled_row();
        let res = census.occt.as_mut().unwrap().result.as_mut().unwrap();
        res.surfaces_by_type.plane = 8;
        let j = judge(
            &census.recorded,
            &Ok(census.occt.clone().unwrap()),
            REL_BAND,
        );
        (census.verdict, census.findings) = (j.verdict, j.findings);
        let row = refine(census);
        assert_eq!(row.verdict, Verdict::Disagree);
        assert_eq!(row.differs(), "distinct surfaces per type");

        // An operand OCCT read with another body count.
        let mut operand = sampled_row();
        let a = operand.occt.as_mut().unwrap().a.measures.as_mut().unwrap();
        a.solids = 2;
        let j = judge(
            &operand.recorded,
            &Ok(operand.occt.clone().unwrap()),
            REL_BAND,
        );
        (operand.verdict, operand.findings) = (j.verdict, j.findings);
        assert_eq!(operand.verdict, Verdict::ExportMismatch);
        let row = refine(operand);
        assert_eq!(row.verdict, Verdict::ExportMismatch);
        assert_eq!(row.differs(), "export of operand A");

        // OCCT's checker rejecting the result OCCT built from chord-trimmed
        // operands is answered by a refined run whose result it accepts.
        let mut rejected = sampled_row();
        let res = rejected.occt.as_mut().unwrap().result.as_mut().unwrap();
        res.valid = false;
        let j = judge(
            &rejected.recorded,
            &Ok(rejected.occt.clone().unwrap()),
            REL_BAND,
        );
        (rejected.verdict, rejected.findings) = (j.verdict, j.findings);
        assert_eq!(rejected.verdict, Verdict::OcctFailed);
        let row = refine(rejected);
        assert_eq!(row.verdict, Verdict::AgreeRefined);
        assert!(row.refined.as_ref().unwrap().withheld.is_empty());
    }

    #[test]
    fn what_sampling_can_cause_is_a_measure_or_occts_checker_and_nothing_else() {
        let f = |kind: FindingKind, text: &str| Finding {
            kind,
            text: text.to_string(),
        };
        use FindingKind::*;
        for can in [
            f(Disagreement, "result volume: kernel 1 vs OCCT 2"),
            f(Disagreement, "result area, both measured by OCCT: …"),
            f(Disagreement, "result cone area, both measured by OCCT: …"),
            f(OcctFailure, "OCCT's own checker rejects OCCT's result: …"),
            f(Note, "raw faces per type (not judged): …"),
        ] {
            assert!(sampling_can_cause(&can), "{}", can.text);
        }
        for cannot in [
            f(Disagreement, "bodies: kernel 1, OCCT 2"),
            f(
                Disagreement,
                "distinct surfaces per type: kernel … vs OCCT …",
            ),
            f(
                Disagreement,
                "OCCT's result is empty: the kernel's has 1 solid(s)",
            ),
            f(
                Disagreement,
                "the kernel's result is empty: OCCT's has 1 solid(s)",
            ),
            f(OcctFailure, "OCCT's boolean reports an error: …"),
            f(OcctFailure, "no OCCT report: timed out"),
            f(
                OcctFailure,
                "OCCT gave no volume or area for its own result",
            ),
            f(
                OperandExport,
                "operand A volume: kernel 1 vs OCCT as read 2",
            ),
            f(OperandExport, "operand A: 1 solid(s) exported, 2 read"),
            f(ResultExport, "kernel result: 2 solid(s) exported, 3 read"),
            f(CensusUnavailable, "OCCT gave no area per surface type …"),
            f(KernelError, "the kernel's boolean returned an error: …"),
            f(Refinement, "kernel result: 1 sampled curve(s) …"),
        ] {
            assert!(!sampling_can_cause(&cannot), "{}", cannot.text);
        }
    }

    #[test]
    fn a_file_outside_the_measured_regime_withholds_the_agreement() {
        let clean = || refined_to(875e-9 * (1.0 + 1e-4));
        // One curve of the result has a chord that turns too far.
        let coarse = Some(RefineStats {
            curves: 4,
            refined: 4,
            coarse: 1,
            max_sagitta_over_chord: 0.04,
            ..RefineStats::default()
        });
        let mut row = sampled_row();
        row.set_refined(4, [stats(0), stats(2), coarse], Ok(clean()), 1.0);
        let reading = row.refined.as_ref().unwrap();
        assert_eq!(reading.verdict, Verdict::Agree);
        assert_eq!(row.verdict, Verdict::Disagree, "the as-exported verdict");
        assert_eq!(reading.max_sagitta_over_chord, Some(0.04));
        assert_eq!(reading.withheld.len(), 1);
        assert_eq!(reading.withheld[0].kind, FindingKind::Refinement);
        assert!(
            reading.withheld[0].text.starts_with(
                "kernel result: 1 sampled curve(s) with a chord whose sagitta is up to 0.0400"
            ),
            "{}",
            reading.withheld[0].text
        );
        assert_eq!(row.differs(), "refinement of kernel result");

        // A polyline of operand A that turns back on itself.
        let doubled = Some(RefineStats {
            curves: 3,
            refined: 2,
            doubled_back: 1,
            max_sagitta_over_chord: 0.01,
            ..RefineStats::default()
        });
        let mut row = sampled_row();
        row.set_refined(4, [doubled, stats(0), stats(4)], Ok(clean()), 1.0);
        assert_eq!(row.verdict, Verdict::Disagree);
        assert_eq!(row.differs(), "refinement of operand A");
        assert!(row.refined.as_ref().unwrap().withheld[0]
            .text
            .contains("turns back on itself"));

        // A refined reading that still differs says both.
        let mut row = sampled_row();
        let mut refined = report();
        refined.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + 5e-5));
        row.set_refined(4, [stats(0), stats(0), coarse], Ok(refined), 1.0);
        assert_eq!(row.verdict, Verdict::Disagree);
        assert_eq!(row.differs(), "refinement of kernel result; volume");
    }

    const TWO_CYLINDERS: &str =
        include_str!("../../corpora/occt_parity_cylinder_cylinder_intersection.step");
    const NO_SAMPLED_CURVE: &str = "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n\
        #1 = CARTESIAN_POINT('',(0.,0.,0.));\nENDSEC;\nEND-ISO-10303-21;\n";

    #[test]
    fn a_steps_files_are_refined_beside_them_and_a_file_without_a_curve_is_passed_as_it_is() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        std::fs::write(path("step000_a.step"), TWO_CYLINDERS).unwrap();
        std::fs::write(path("step000_b.step"), NO_SAMPLED_CURVE).unwrap();
        let mut s = step();
        s.a_step = Some(path("step000_a.step"));
        s.b_step = Some(path("step000_b.step"));
        s.result_step = None;

        let files = refine_step_files(&s, 4).unwrap();
        assert_eq!(files.a, path("step000_a.refined.step"));
        assert_eq!(files.a, refined_path(&path("step000_a.step")));
        assert_eq!(files.b, path("step000_b.step"), "nothing to refine");
        assert_eq!(files.ours, None);
        let [a, b, ours] = files.stats;
        assert_eq!((a.unwrap().curves, a.unwrap().refined), (11, 11));
        assert_eq!(b, Some(RefineStats::default()));
        assert_eq!(ours, None);
        let written = std::fs::read_to_string(&files.a).unwrap();
        assert_eq!(
            written,
            crate::assay::step_refine::refine_sampled_curves(TWO_CYLINDERS, 4)
                .unwrap()
                .text
        );
        assert!(!path("step000_b.refined.step").exists());
        // The file as exported is untouched.
        assert_eq!(
            std::fs::read_to_string(path("step000_a.step")).unwrap(),
            TWO_CYLINDERS
        );

        // The result, when there is one, is the third slot.
        std::fs::write(path("step000_ours.step"), TWO_CYLINDERS).unwrap();
        s.result_step = Some(path("step000_ours.step"));
        let files = refine_step_files(&s, 4).unwrap();
        assert_eq!(files.ours, Some(path("step000_ours.refined.step")));
        assert_eq!(files.stats[2].unwrap().refined, 11);

        // No reading without its files.
        s.result_step = Some(path("gone.step"));
        assert!(refine_step_files(&s, 4)
            .unwrap_err()
            .starts_with("cannot read"));
        s.a_step = None;
        assert_eq!(
            refine_step_files(&s, 4),
            Err("operand A has no STEP file".to_string())
        );
        s.a_step = Some(path("step000_b.step"));
        std::fs::write(path("junk.step"), "not a step file").unwrap();
        s.b_step = Some(path("junk.step"));
        assert!(refine_step_files(&s, 4).unwrap_err().contains("junk.step"));
    }

    #[test]
    fn a_steps_files_are_counted_when_written_and_again_from_disk() {
        use crate::recording_kernel::ShapeCapture;
        let calls = vec![BooleanCall {
            index: 0,
            op: OcctOp::Union,
            feature: None,
            a: ShapeCapture {
                step: Ok(TWO_CYLINDERS.to_string()),
                measures: kernel(CUBE, CUBE_AREA, 4),
            },
            b: ShapeCapture {
                step: Ok(NO_SAMPLED_CURVE.to_string()),
                measures: kernel(CUBE, CUBE_AREA, 6),
            },
            result: ResultCapture::Empty,
            capture_secs: 0.0,
        }];
        let dir = tempfile::tempdir().unwrap();
        let mut s = write_steps(&calls, dir.path(), None).unwrap().remove(0);
        let census = file_census(TWO_CYLINDERS).unwrap();
        assert_eq!(census.faces_by_type.total(), 4);
        assert_eq!(
            s.file_census,
            [Some(census), Some(FileCensus::default()), None]
        );
        assert_eq!(s.sampled_curves, [11, 0, 0]);
        // A report written before the census was recorded gets it from the
        // files that are still there, and only where it has none.
        s.file_census = [None, Some(census), None];
        s.result_step = Some(dir.path().join("gone.step"));
        s.fill_file_census();
        assert_eq!(s.file_census, [Some(census), Some(census), None]);
    }

    fn entry(row: &ParityRow, verdict: AdjudicatedAs) -> Adjudication {
        Adjudication {
            case: row.case_id.clone(),
            step: row.recorded.step,
            verdict,
            measured: Fingerprint::of(row),
            note: String::new(),
        }
    }

    #[test]
    fn an_adjudication_counts_only_while_its_row_measures_what_it_recorded() {
        let named = |mut row: ParityRow, id: &str| {
            row.case_id = id.to_string();
            row
        };
        let disagreeing = |id: &str, off: f64| {
            let mut r = report();
            r.result.as_mut().unwrap().volume = Some(875e-9 * (1.0 + off));
            named(row_of(step(), r), id)
        };
        // The kernel's boolean returned an error inside a CORRECT case.
        let kernel_error = |id: &str| {
            let mut s = step();
            s.result = KernelResult::Error {
                message: "typed".to_string(),
            };
            s.result_step = None;
            let mut r = report();
            r.ours = None;
            let row = named(row_of(s, r), id);
            assert_eq!(row.verdict, Verdict::KernelError);
            row
        };
        let agreeing = named(row_of(step(), report()), "agrees");
        let wrong = disagreeing("occt", 1e-3);
        let moved_then = disagreeing("moved", 1e-3);
        // OCCT's result 5e-6 of its volume further: half a percent of the
        // difference, five times the band.
        let moved_now = disagreeing("moved", 1.005e-3);
        let same_then = disagreeing("kernel", 1e-3);
        let same_now = disagreeing("kernel", 1e-3 + 5e-7); // inside the band
        let undecided = disagreeing("undecided", 1e-3);
        let unlisted = disagreeing("unlisted", 1e-3);
        let exported = disagreeing("export", 1e-3);
        let gone = disagreeing("gone", 1e-3);
        let error_listed = kernel_error("error-listed");
        let error_unlisted = kernel_error("error-unlisted");

        let table = AdjudicationTable {
            about: String::new(),
            rows: vec![
                entry(&wrong, AdjudicatedAs::OcctWrong),
                entry(&moved_then, AdjudicatedAs::OcctWrong),
                entry(&same_then, AdjudicatedAs::KernelWrong),
                entry(&undecided, AdjudicatedAs::Open),
                entry(&exported, AdjudicatedAs::Export),
                entry(&error_listed, AdjudicatedAs::KernelWrong),
                entry(&gone, AdjudicatedAs::Comparison),
                // Written when the row disagreed; it agrees now.
                Adjudication {
                    case: "agrees".to_string(),
                    ..entry(&wrong, AdjudicatedAs::OcctWrong)
                },
            ],
        };
        let rows = vec![
            agreeing,
            wrong,
            moved_now,
            same_now,
            undecided,
            unlisted,
            exported,
            error_listed,
            error_unlisted,
        ];
        let s = adjudicate(&rows, &table);
        assert_eq!(s.rows, 8);
        assert_eq!(
            s.adjudicated,
            BTreeMap::from([
                ("EXPORT".to_string(), 1),
                ("KERNEL_WRONG".to_string(), 1),
                ("OCCT_WRONG".to_string(), 1)
            ])
        );
        // A row with no entry is not adjudicated, whatever its verdict.
        assert_eq!(
            s.unlisted,
            vec!["unlisted#0".to_string(), "error-unlisted#0".to_string()]
        );
        assert_eq!(s.open, vec!["undecided#0".to_string()]);
        // A kernel error has no result for an entry to hold: its entry is
        // stale from the day it is written, and the row stays not
        // adjudicated.
        assert_eq!(s.stale.len(), 2);
        assert!(
            s.stale[0].starts_with("moved#0: OCCT's result: volume was 8.75875"),
            "{}",
            s.stale[0]
        );
        assert!(
            s.stale[1]
                .starts_with("error-listed#0: as recorded, nothing holds the kernel's result"),
            "{}",
            s.stale[1]
        );
        assert_eq!(s.obsolete, vec!["agrees#0".to_string()]);
        assert_eq!(s.absent, vec!["gone#0".to_string()]);
        assert_eq!(s.not_adjudicated, 5);
        // The kernel's own rows are reported apart and are not a pass.
        assert_eq!(s.kernel_wrong, vec!["kernel#0".to_string()]);
        assert_eq!(s.export, vec!["export#0".to_string()]);
        assert_eq!(s.outstanding, 7);
        assert!(
            s.line().starts_with(
                "7 outstanding of 8 rows that do not agree: 5 not adjudicated (2 unlisted, 1 \
                 OPEN, 2 stale), 1 KERNEL_WRONG, 1 EXPORT; adjudicated: "
            ),
            "{}",
            s.line()
        );

        // Every row adjudicated as OCCT's or the comparison's: nothing
        // outstanding.
        let only = disagreeing("occt", 1e-3);
        let table = AdjudicationTable {
            about: String::new(),
            rows: vec![entry(&only, AdjudicatedAs::OcctWrong)],
        };
        let s = adjudicate(&[only], &table);
        assert_eq!((s.rows, s.outstanding, s.not_adjudicated), (1, 0, 0));
    }

    #[test]
    fn a_fingerprint_names_what_changed() {
        let mut r = report();
        r.result.as_mut().unwrap().volume = Some(875e-9 * 1.001);
        let row = row_of(step(), r);
        let was = Fingerprint::of(&row);
        assert_eq!(was.matches(&was), Ok(()));
        assert_eq!(
            (was.verdict, was.differs.as_str()),
            (Verdict::Disagree, "volume")
        );

        let mut now = was.clone();
        now.verdict = Verdict::OcctFailed;
        assert!(was
            .matches(&now)
            .unwrap_err()
            .starts_with("verdict was DISAGREE"));
        let mut now = was.clone();
        now.differs = "bodies; volume".to_string();
        assert!(was.matches(&now).unwrap_err().starts_with("what differs"));
        // A side that is no longer measured, or newly is.
        let mut now = was.clone();
        now.occt_result = None;
        assert_eq!(
            was.matches(&now),
            Err("OCCT's result: was measured, is not".to_string())
        );
        let mut now = was.clone();
        now.kernel_result.as_mut().unwrap().area = None;
        assert!(was
            .matches(&now)
            .unwrap_err()
            .starts_with("the kernel's result, its own measures: area was 6.0"));
        // Inside the band a number is the same number; outside it is not.
        let mut now = was.clone();
        now.operands[1].volume = Some(CUBE * (1.0 + 0.5 * REL_BAND));
        assert_eq!(was.matches(&now), Ok(()));
        now.operands[1].volume = Some(CUBE * (1.0 + 2.0 * REL_BAND));
        assert!(was
            .matches(&now)
            .unwrap_err()
            .starts_with("operand B, the kernel's own measures: volume was"));
        let mut now = was.clone();
        now.operands_as_read[0].as_mut().unwrap().valid = Some(false);
        assert!(was
            .matches(&now)
            .unwrap_err()
            .starts_with("operand A as OCCT reads it: OCCT's checker said"));
        // It survives the table's JSON.
        let back: Fingerprint =
            serde_json::from_str(&serde_json::to_string(&was).unwrap()).unwrap();
        assert_eq!(back, was);
    }

    #[test]
    fn a_fingerprint_holds_each_result_and_not_the_difference_between_them() {
        // OCCT's result 10 % above the kernel's: a row adjudicated as
        // OCCT's error. OCCT is no oracle on it.
        let row_with = |kernel_volume: f64| {
            let mut s = step();
            let KernelResult::Solids { measures } = &mut s.result else {
                unreachable!()
            };
            measures.volume = Some(kernel_volume);
            let mut r = refined_to(kernel_volume);
            r.result.as_mut().unwrap().volume = Some(875e-9 * 1.1);
            row_of(s, r)
        };
        let was = Fingerprint::of(&row_with(875e-9));
        assert_eq!(was.differs, "volume");
        // The kernel's result moves by 5e-5 of its volume: the difference
        // between the two results changes by a two-thousandth of itself.
        let moved = row_with(875e-9 * (1.0 + 5e-5));
        let (d0, d1) = (0.1 / 1.1, (0.1 - 5e-5) / 1.1);
        assert!((moved.diffs.result_volume.unwrap() - d1).abs() < 1e-9);
        assert!((d0 - d1) / d0 < 0.01, "under 1 % of the difference");
        let now = Fingerprint::of(&moved);
        assert_eq!((now.verdict, now.differs.as_str()), (was.verdict, "volume"));
        let why = was.matches(&now).unwrap_err();
        assert!(
            why.starts_with("the kernel's result, its own measures: volume was 8.750000000e-7"),
            "{why}"
        );
        assert!(why.contains("moved by 5.000e-5"), "{why}");
        // By less than the band it is the same result.
        assert_eq!(
            was.matches(&Fingerprint::of(&row_with(875e-9 * (1.0 + 5e-7)))),
            Ok(())
        );
        // Where the kernel has no exact volume, OCCT's reading of the
        // kernel's file is what holds the kernel's result.
        let unmeasured = |as_read: f64| {
            let mut row = row_with(875e-9);
            let KernelResult::Solids { measures } = &mut row.recorded.result else {
                unreachable!()
            };
            measures.volume = None;
            let ours = row.occt.as_mut().unwrap().ours.as_mut().unwrap();
            ours.measures.as_mut().unwrap().volume = Some(as_read);
            Fingerprint::of(&row)
        };
        let why = unmeasured(875e-9)
            .matches(&unmeasured(875e-9 * (1.0 + 5e-5)))
            .unwrap_err();
        assert!(
            why.starts_with("the kernel's result as OCCT reads it: volume was"),
            "{why}"
        );
    }

    #[test]
    fn a_fingerprint_sees_an_area_per_type_a_body_count_and_a_census_move() {
        // Two surface types whose areas differ between the results by
        // 3e-6 each way: the totals agree, both types are findings.
        let half = CUBE_AREA / 2.0;
        let split = |plane: f64, cylinder: f64| AreaCensus {
            plane,
            cylinder,
            ..AreaCensus::default()
        };
        let row_with = |ours: AreaCensus| {
            let mut r = report();
            r.result.as_mut().unwrap().area_by_type =
                Some(split(half * (1.0 - 3e-6), half * (1.0 + 3e-6)));
            let read = r.ours.as_mut().unwrap().measures.as_mut().unwrap();
            read.area_by_type = Some(ours);
            row_of(step(), r)
        };
        let then = row_with(split(half, half));
        assert_eq!(then.differs(), "cylinder area; plane area");
        assert!(then.diffs.result_area.unwrap() <= REL_BAND);
        // The kernel's result now has 1e-3 less cylinder and as much more
        // plane: the same verdict, the same two types, the totals in band.
        let now = row_with(split(half * (1.0 + 1e-3), half * (1.0 - 1e-3)));
        assert_eq!(now.differs(), then.differs());
        assert_eq!(now.verdict, then.verdict);
        assert!(now.diffs.result_area.unwrap() <= REL_BAND);
        assert!(now.diffs.result_volume.unwrap() <= REL_BAND);
        let why = Fingerprint::of(&then)
            .matches(&Fingerprint::of(&now))
            .unwrap_err();
        assert!(
            why.starts_with("the kernel's result as OCCT reads it: plane area was 3.0"),
            "{why}"
        );

        // Two bodies for one, then three for one: `bodies` both times.
        let bodies = |n: usize| {
            let mut r = report();
            r.result.as_mut().unwrap().solids = n;
            row_of(step(), r)
        };
        assert_eq!(bodies(2).differs(), bodies(3).differs());
        assert_eq!(
            Fingerprint::of(&bodies(2)).matches(&Fingerprint::of(&bodies(3))),
            Err("OCCT's result: solids were 2, are 3".to_string())
        );
        // The kernel's own body count, with OCCT's unchanged.
        let mut two = bodies(3);
        let KernelResult::Solids { measures } = &mut two.recorded.result else {
            unreachable!()
        };
        measures.solids = 2;
        assert_eq!(two.differs(), bodies(3).differs());
        assert_eq!(
            Fingerprint::of(&bodies(3)).matches(&Fingerprint::of(&two)),
            Err("the kernel's result, its own measures: solids were 1, are 2".to_string())
        );

        // The kernel's own per-type area is the area of its mesh: it moves
        // with the tessellation and is no part of what was adjudicated.
        let mut remeshed = bodies(3);
        let KernelResult::Solids { measures } = &mut remeshed.recorded.result else {
            unreachable!()
        };
        measures.area_by_type = Some(split(half * 1.01, half));
        assert_eq!(
            Fingerprint::of(&bodies(3)).matches(&Fingerprint::of(&remeshed)),
            Ok(())
        );

        // A census of distinct surfaces that differs by one, then by two.
        let census = |planes: usize| {
            let mut r = report();
            r.result.as_mut().unwrap().surfaces_by_type.plane = planes;
            row_of(step(), r)
        };
        assert_eq!(census(8).differs(), "distinct surfaces per type");
        assert_eq!(census(8).differs(), census(7).differs());
        let why = Fingerprint::of(&census(8))
            .matches(&Fingerprint::of(&census(7)))
            .unwrap_err();
        assert!(
            why.starts_with("OCCT's result: distinct surfaces per type were plane 8, are plane 7"),
            "{why}"
        );
        // Raw faces, which no verdict uses, are held too: another face
        // count is another shape.
        let mut faces = census(8);
        let read = faces.occt.as_mut().unwrap().ours.as_mut().unwrap();
        read.measures.as_mut().unwrap().faces_by_type.plane = 10;
        let j = judge(&faces.recorded, &Ok(faces.occt.clone().unwrap()), REL_BAND);
        (faces.verdict, faces.findings) = (j.verdict, j.findings);
        assert!(Fingerprint::of(&census(8))
            .matches(&Fingerprint::of(&faces))
            .is_err());
    }

    #[test]
    fn a_replayed_case_takes_its_rows_place_and_the_counts_follow() {
        let named = |mut row: ParityRow, id: &str, step: usize| {
            row.case_id = id.to_string();
            row.recorded.step = step;
            row
        };
        let agreeing = |id: &str, step: usize| named(row_of(self::step(), report()), id, step);
        let disagreeing = |id: &str, step: usize| {
            let mut r = report();
            r.result.as_mut().unwrap().solids = 2;
            named(row_of(self::step(), r), id, step)
        };
        let rows = vec![
            agreeing("a", 0),
            disagreeing("b", 0),
            agreeing("b", 1),
            agreeing("c", 0),
        ];
        let mut report = ParityReport {
            commit: "run".to_string(),
            occt_version: "7.9.2".to_string(),
            band: REL_BAND,
            suites: vec![SuiteSummary {
                name: "t".to_string(),
                source: String::new(),
                cases: 5,
                categories: [(CORRECT.to_string(), 4), ("ERROR".to_string(), 1)].into(),
                correct_cases: 4,
                correct_cases_without_boolean: 1,
                recording_secs_total: 0.0,
                recording_secs_max: 0.0,
                counts: VerdictCounts::of(&rows),
            }],
            totals: VerdictCounts::of(&rows),
            distributions: distributions(&rows, REL_BAND),
            coverage: Coverage::of(&rows),
            run: Value::Null,
            adjudication: None,
            reruns: Vec::new(),
            documents: [("c".to_string(), document_hash("c's document"))].into(),
            rows,
        };
        assert_eq!((report.totals.agree, report.totals.disagree), (3, 1));
        assert_eq!(
            crate::assay::categorize::Category::SupportedCorrect.label(),
            CORRECT
        );

        // A case the report holds no row of: its category in the run is
        // not known (ERROR, or CORRECT without a boolean).
        let before = report.clone();
        assert!(report
            .replace_case("d", "fix", CORRECT, vec![agreeing("d", 0)])
            .unwrap_err()
            .contains("holds no row"));
        // Rows of another case, or rows of a case that is not CORRECT.
        assert!(report
            .replace_case("b", "fix", CORRECT, vec![agreeing("c", 0)])
            .is_err());
        assert!(report
            .replace_case("b", "fix", "ERROR", vec![agreeing("b", 0)])
            .is_err());
        assert_eq!(report, before, "a refused replay changes nothing");

        // The fixed kernel: both rows of `b` agree, in `b`'s place.
        let mut new = vec![agreeing("b", 0), agreeing("b", 1)];
        new[0].suite = "single".to_string();
        let line = report
            .replace_case("b", "fix", CORRECT, new)
            .unwrap()
            .line();
        assert_eq!(
            line,
            "b: SUPPORTED_CORRECT at fix; rows 0 DISAGREE, 1 AGREE → 0 AGREE, 1 AGREE"
        );
        let keys: Vec<String> = report.rows.iter().map(ParityRow::key).collect();
        assert_eq!(keys, ["a#0", "b#0", "b#1", "c#0"]);
        assert!(report.rows.iter().all(|r| r.suite == "t"));
        assert_eq!((report.totals.agree, report.totals.disagree), (4, 0));
        assert_eq!(report.suites[0].counts, report.totals);
        assert_eq!(report.suites[0].categories, before.suites[0].categories);
        assert_eq!(report.commit, "run", "the run's commit is the other rows'");

        // A later kernel returns a typed error for the case: it is not
        // CORRECT, its booleans are not compared, its rows leave.
        let rerun = report
            .replace_case("b", "later", "ERROR", Vec::new())
            .unwrap()
            .clone();
        assert_eq!(
            rerun.rows_in_run,
            [(0, Verdict::Disagree), (1, Verdict::Agree)]
        );
        assert!(rerun.rows_now.is_empty());
        assert_eq!(
            rerun.line(),
            "b: ERROR at later; rows 0 DISAGREE, 1 AGREE → none"
        );
        assert_eq!(report.reruns.len(), 1);
        assert_eq!(report.totals.total(), 2);
        let s = &report.suites[0];
        assert_eq!(
            (s.correct_cases, s.correct_cases_without_boolean, s.cases),
            (3, 1, 5)
        );
        assert_eq!(s.categories[CORRECT], 3);
        assert_eq!(s.categories["ERROR"], 2);

        // And back, with one boolean: the category is known from the
        // replay before, the run's rows are still the run's.
        let rerun = report
            .replace_case("b", "last", CORRECT, vec![agreeing("b", 0)])
            .unwrap()
            .clone();
        assert_eq!(rerun.rows_in_run.len(), 2);
        assert_eq!(rerun.rows_now, [(0, Verdict::Agree)]);
        assert_eq!(report.rows.last().unwrap().key(), "b#0");
        assert_eq!(report.suites[0].categories, before.suites[0].categories);
        assert_eq!(report.suites[0].correct_cases, 4);

        // A report written before reruns existed reads with none.
        let mut json = serde_json::to_value(&before).unwrap();
        json.as_object_mut().unwrap().remove("reruns");
        json.as_object_mut().unwrap().remove("documents");
        let old: ParityReport = serde_json::from_value(json).unwrap();
        assert!(old.reruns.is_empty() && old.documents.is_empty());

        // ── Replays, all or none ──
        let mut report = before.clone();
        let replay = |case: &str, rows: Vec<ParityRow>| CaseReplay {
            case: case.to_string(),
            category: if rows.is_empty() { "ERROR" } else { CORRECT }.to_string(),
            failure: None,
            document: Some(document_hash(&format!("{case}'s document"))),
            rows,
        };
        // A case that did not load comes back ERROR with no rows — as a
        // case the kernel refuses does. It is not one: nothing is replaced,
        // not even the good replay handed in with it.
        let not_loaded = CaseReplay {
            failure: Some("case b not in [\"corpus\"]".to_string()),
            ..replay("b", Vec::new())
        };
        let err = report
            .replace_cases("fix", vec![replay("a", vec![agreeing("a", 0)]), not_loaded])
            .unwrap_err();
        assert!(
            err.starts_with("b: the replay failed, which says nothing of the kernel"),
            "{err}"
        );
        assert_eq!(report, before);
        // Without the failure the same replay IS the kernel refusing the
        // case, and its rows leave.
        report
            .replace_cases("fix", vec![replay("b", Vec::new())])
            .unwrap();
        assert!(report.rows.iter().all(|r| r.case_id != "b"));
        assert_eq!(report.documents["b"], document_hash("b's document"));
        // Another document under the same id is another case.
        let mut report = before.clone();
        let other = CaseReplay {
            document: Some(document_hash("c, edited")),
            ..replay("c", vec![agreeing("c", 0)])
        };
        let err = report.replace_cases("fix", vec![other]).unwrap_err();
        assert!(
            err.contains("is not the one the report holds rows of"),
            "{err}"
        );
        let unnamed = CaseReplay {
            document: None,
            ..replay("c", vec![agreeing("c", 0)])
        };
        assert!(report.replace_cases("fix", vec![unnamed]).is_err());
        assert_eq!(report, before);
        // The same document, and one the report had no hash of.
        report
            .replace_cases(
                "fix",
                vec![
                    replay("c", vec![agreeing("c", 0)]),
                    replay("a", vec![agreeing("a", 0)]),
                ],
            )
            .unwrap();
        assert_eq!(report.reruns.len(), 2);
        assert_eq!(report.documents["a"], document_hash("a's document"));
    }

    #[test]
    fn a_document_hash_is_fnv_1a() {
        assert_eq!(document_hash(""), "cbf29ce484222325");
        assert_eq!(document_hash("a"), "af63dc4c8601ec8c");
        assert_ne!(document_hash("{\"x\":1}"), document_hash("{\"x\":2}"));
    }

    #[test]
    fn an_entry_that_holds_the_kernels_result_by_nothing_is_stale() {
        // No exact kernel measure of the result (it is bounded by sampled
        // curves) and OCCT could not read it: the fingerprint has the
        // kernel's counts and nothing else of its result.
        let unread = || {
            let mut s = step();
            let KernelResult::Solids { measures } = &mut s.result else {
                unreachable!()
            };
            (measures.volume, measures.area) = (None, None);
            let mut r = report();
            r.ours = None;
            let mut row = row_of(s, r);
            row.verdict = Verdict::Disagree; // whatever it was judged
            row
        };
        let then = Fingerprint::of(&unread());
        assert!(then.kernel_result.is_some() && then.kernel_result_as_read.is_none());
        assert!(then.holds_kernel_result().is_err());
        // The same row again: every field equal, and still not held.
        let why = then.matches(&Fingerprint::of(&unread())).unwrap_err();
        assert!(
            why.starts_with("as recorded, nothing holds the kernel's result"),
            "{why}"
        );
        // An entry that did hold it, against a row that no longer does.
        let held = Fingerprint::of(&row_of(step(), report()));
        assert_eq!(held.holds_kernel_result(), Ok(()));
        let mut now = held.clone();
        now.kernel_result_as_read = None;
        now.kernel_result.as_mut().unwrap().volume = None;
        now.kernel_result.as_mut().unwrap().area = None;
        let why = held.matches(&now).unwrap_err();
        assert!(
            why.starts_with("nothing holds the kernel's result"),
            "{why}"
        );
        // Either measure holds it: the kernel's exact volume alone, or
        // OCCT's reading alone.
        let mut exact_only = held.clone();
        exact_only.kernel_result_as_read = None;
        assert_eq!(exact_only.holds_kernel_result(), Ok(()));
        let mut read_only = held.clone();
        read_only.kernel_result.as_mut().unwrap().volume = None;
        read_only.kernel_result.as_mut().unwrap().area = None;
        assert_eq!(read_only.holds_kernel_result(), Ok(()));
        // A kernel error has no result to hold; an empty result is held
        // exactly — no body, zero volume.
        let mut errored = step();
        errored.result = KernelResult::Error {
            message: "typed".to_string(),
        };
        errored.result_step = None;
        let mut r = report();
        r.ours = None;
        assert!(Fingerprint::of(&row_of(errored, r.clone()))
            .holds_kernel_result()
            .is_err());
        let mut empty = step();
        empty.result = KernelResult::Empty;
        empty.result_step = None;
        let empty = Fingerprint::of(&row_of(empty, r));
        assert_eq!(empty.kernel_result, Some(ShapePrint::empty()));
        assert_eq!(empty.holds_kernel_result(), Ok(()));
    }

    #[test]
    fn the_table_refuses_a_row_named_twice_and_the_checked_in_table_parses() {
        let row = row_of(step(), report());
        let twice = AdjudicationTable {
            about: String::new(),
            rows: vec![
                entry(&row, AdjudicatedAs::Open),
                entry(&row, AdjudicatedAs::OcctWrong),
            ],
        };
        let json = serde_json::to_string(&twice).unwrap();
        assert_eq!(
            AdjudicationTable::parse(&json),
            Err("c#0 is adjudicated twice".to_string())
        );
        let table =
            AdjudicationTable::parse(include_str!("../../corpora/occt_parity_adjudications.json"))
                .expect("the checked-in adjudication table");
        for a in &table.rows {
            assert!(!a.note.trim().is_empty(), "{} has no note", a.key());
            assert!(
                !a.measured.verdict.agrees(),
                "{} adjudicates a row that agrees",
                a.key()
            );
            // An entry that cannot count is not an adjudication.
            assert_eq!(a.measured.holds_kernel_result(), Ok(()), "{}", a.key());
        }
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
