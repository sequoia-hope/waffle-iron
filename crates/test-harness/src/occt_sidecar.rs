//! Wrapper around the `occt_boolean` sidecar: one boolean through
//! OpenCASCADE (OCCT) as a BLACK BOX, with the measures an independent
//! kernel can be compared on (kernel 1.0 gate 1.4, `docs/kernel_1_0.md` §1).
//!
//! The sidecar is `sidecars/occt/` built by `scripts/build_occt_sidecar.sh`
//! into `target/occt-sidecar/occt_boolean`. It is a dev-only oracle, the same
//! policy as the Cherchi sidecar: we call OCCT's public entry points and do
//! not read its source. A caller that finds no binary prints a `SKIP` line
//! and returns ([`occt_boolean_bin`]), so a machine without OCCT stays green.
//!
//! Everything here is in the KERNEL's units (metres): the sidecar reports in
//! OCCT's model unit and says which, and [`run_occt_boolean`] converts.

use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// The sidecar binary under the workspace's `target/`, where
/// `scripts/build_occt_sidecar.sh` puts it.
pub fn occt_boolean_bin_default() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("target/occt-sidecar/occt_boolean")
}

/// Resolve the sidecar binary: `OCCT_BOOLEAN_BIN`, else
/// [`occt_boolean_bin_default`]. `None` — after printing a `SKIP` line — when
/// it does not exist; the caller returns so the test counts as
/// configuration-skipped, not failed.
pub fn occt_boolean_bin() -> Option<PathBuf> {
    let p = std::env::var_os("OCCT_BOOLEAN_BIN")
        .map(PathBuf::from)
        .unwrap_or_else(occt_boolean_bin_default);
    if !p.exists() {
        eprintln!(
            "[occt-sidecar] SKIP: OCCT boolean sidecar not found at `{}`. \
             Build it with scripts/build_occt_sidecar.sh (needs the system \
             OpenCASCADE) or set OCCT_BOOLEAN_BIN.",
            p.display()
        );
        return None;
    }
    Some(p)
}

/// The boolean asked of OCCT. `Cut` is `a − b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OcctOp {
    Union,
    Cut,
    Intersect,
}

impl OcctOp {
    /// The sidecar's command-line word.
    pub const fn arg(self) -> &'static str {
        match self {
            OcctOp::Union => "union",
            OcctOp::Cut => "cut",
            OcctOp::Intersect => "intersect",
        }
    }
}

/// Faces counted per underlying surface type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FaceCensus {
    pub plane: usize,
    pub cylinder: usize,
    pub cone: usize,
    pub sphere: usize,
    pub torus: usize,
    /// Anything else (a B-spline, a surface of revolution, …).
    pub other: usize,
}

impl FaceCensus {
    pub const fn total(&self) -> usize {
        self.plane + self.cylinder + self.cone + self.sphere + self.torus + self.other
    }

    /// `(label, count)` in the fixed order plane … other.
    pub const fn entries(&self) -> [(&'static str, usize); 6] {
        [
            ("plane", self.plane),
            ("cylinder", self.cylinder),
            ("cone", self.cone),
            ("sphere", self.sphere),
            ("torus", self.torus),
            ("other", self.other),
        ]
    }
}

/// Face area summed per underlying surface type.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct AreaCensus {
    pub plane: f64,
    pub cylinder: f64,
    pub cone: f64,
    pub sphere: f64,
    pub torus: f64,
    pub other: f64,
}

impl AreaCensus {
    /// `(label, area)` in the fixed order plane … other.
    pub const fn entries(&self) -> [(&'static str, f64); 6] {
        [
            ("plane", self.plane),
            ("cylinder", self.cylinder),
            ("cone", self.cone),
            ("sphere", self.sphere),
            ("torus", self.torus),
            ("other", self.other),
        ]
    }

    fn scaled(self, k: f64) -> Self {
        Self {
            plane: self.plane * k,
            cylinder: self.cylinder * k,
            cone: self.cone * k,
            sphere: self.sphere * k,
            torus: self.torus * k,
            other: self.other * k,
        }
    }
}

/// What OCCT reports about one shape. Lengths in metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcctMeasures {
    /// `BRepCheck_Analyzer` finds no fault.
    pub valid: bool,
    /// The checker's own text (truncated).
    pub check: String,
    /// Volume (`BRepGProp`, adaptive); `None` when the integration gave no
    /// number.
    pub volume: Option<f64>,
    /// The integrator's own estimate of the volume's relative error.
    pub volume_rel_err: Option<f64>,
    /// Surface area (`BRepGProp`, adaptive).
    pub area: Option<f64>,
    pub area_rel_err: Option<f64>,
    pub solids: usize,
    pub shells: usize,
    pub faces: usize,
    pub edges: usize,
    pub vertices: usize,
    /// Faces per surface type, as the shape stands.
    pub faces_by_type: FaceCensus,
    /// Area per surface type; `None` when a face's area could not be read.
    pub area_by_type: Option<AreaCensus>,
    /// DISTINCT surfaces per type: faces that lie on one surface in space
    /// (same plane; same axis and radius; …) count once. The census that
    /// does not depend on where a kernel splits a surface into faces.
    pub surfaces_by_type: FaceCensus,
    /// Faces per surface type after `ShapeUpgrade_UnifySameDomain` merged
    /// adjacent faces of one surface. Recorded, not judged: OCCT does not
    /// merge every such pair (two halves of a cone that would close into a
    /// periodic face stay two). `None` when the unification failed.
    pub unified_faces_by_type: Option<FaceCensus>,
    /// OCCT class names of the faces counted as `other`.
    pub other_surface_classes: BTreeMap<String, usize>,
    /// The largest tolerance on the shape (what OCCT assigned on reading, or
    /// what the boolean left).
    pub max_tolerance: Option<f64>,
}

/// One STEP file as OCCT read it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcctShape {
    pub read_ok: bool,
    pub read_message: String,
    /// `None` when the file gave no shape.
    pub measures: Option<OcctMeasures>,
}

/// OCCT's own account of the boolean.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcctBooleanStatus {
    /// Both operands were read, so the boolean ran.
    pub attempted: bool,
    /// The algorithm reported an error alert or left no result
    /// (`BRepAlgoAPI_*::HasErrors`).
    pub has_errors: bool,
    pub has_warnings: bool,
    /// The alert text, truncated.
    pub messages: String,
}

/// How far the vertices of one shape lie from the boundary of another.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VertexDistance {
    /// Vertices of the first shape.
    pub vertices: usize,
    /// Shells of the second: its boundary.
    pub shells: usize,
    /// Vertices OCCT gave no distance for.
    pub unmeasured: usize,
    /// The largest distance, in metres; `None` when none was measured.
    pub max: Option<f64>,
}

/// The two results held against each other point by point (part of the
/// sidecar's `--evidence`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct VertexDistances {
    /// The vertices of the kernel's result as read against OCCT's result.
    /// The kernel's own vertices are exact points of its result (the sample
    /// points of a sampled intersection curve included), so this reads at
    /// the precision of the geometry — except for a vertex the STEP reader
    /// adds where an edge crosses its surface's seam (on a chord, when the
    /// edge is a sampled curve), and to within the tolerance OCCT puts on
    /// its own result ([`OcctMeasures::max_tolerance`]).
    pub ours_to_result: VertexDistance,
    /// OCCT's vertices against the kernel's result as read. A polyline edge
    /// trims its faces along chords, so on a sampled curve this reads the
    /// chord's sagitta at best.
    pub result_to_ours: VertexDistance,
}

/// The volume the two operands share, estimated without a boolean (part of
/// the sidecar's `--evidence`): a lattice of `per_axis`³ cell-centre points
/// over the intersection of the operands' bounding boxes, each classified
/// against both operands by OCCT's point classifier. Its resolution is one
/// cell: it settles a gross difference between two results, not a fine one.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OverlapLattice {
    pub per_axis: usize,
    /// Points classified (0 when the bounding boxes do not meet).
    pub points: usize,
    /// Volume of the lattice's box, m³.
    pub box_volume: f64,
    /// `box_volume · both / points`, m³.
    pub volume: f64,
    /// Points strictly inside both operands.
    pub both: usize,
    pub a_only: usize,
    pub b_only: usize,
    pub neither: usize,
    /// Points on the boundary of an operand.
    pub on: usize,
    /// Points OCCT did not classify.
    pub failed: usize,
}

/// Everything one sidecar run reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcctBooleanReport {
    pub occt_version: String,
    pub op: OcctOp,
    /// Relative accuracy asked of the adaptive integration.
    pub integration_eps: Option<f64>,
    /// Operand A (the target) as OCCT read it.
    pub a: OcctShape,
    /// Operand B (the tool) as OCCT read it.
    pub b: OcctShape,
    pub boolean: OcctBooleanStatus,
    /// OCCT's result; `None` when the boolean did not run or failed.
    pub result: Option<OcctMeasures>,
    /// The kernel's own result as OCCT read it, when one was given.
    pub ours: Option<OcctShape>,
    /// Evidence was asked for, and both results exist.
    #[serde(default)]
    pub vertex_distance: Option<VertexDistances>,
    /// Evidence was asked for, and both operands were read.
    #[serde(default)]
    pub overlap_lattice: Option<OverlapLattice>,
}

/// Why a sidecar run produced no report.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum OcctError {
    #[error("cannot start the OCCT sidecar: {0}")]
    Spawn(String),
    #[error("OCCT sidecar still running after {secs} s (killed)")]
    TimedOut { secs: u64 },
    #[error("OCCT sidecar exited with {status}: {stderr_tail}")]
    Failed { status: String, stderr_tail: String },
    #[error("OCCT sidecar output is not the expected JSON object: {reason}")]
    BadOutput { reason: String },
}

/// The sidecar's JSON, before unit conversion.
#[derive(Deserialize)]
struct RawReport {
    occt_version: String,
    length_unit: String,
    integration_eps: Option<f64>,
    op: OcctOp,
    a: OcctShape,
    b: OcctShape,
    boolean: OcctBooleanStatus,
    result: Option<OcctMeasures>,
    ours: Option<OcctShape>,
    #[serde(default)]
    vertex_distance: Option<VertexDistances>,
    #[serde(default)]
    overlap_lattice: Option<OverlapLattice>,
}

fn measures_to_metres(mut m: OcctMeasures, k: f64) -> OcctMeasures {
    m.volume = m.volume.map(|v| v * k * k * k);
    m.area = m.area.map(|a| a * k * k);
    m.area_by_type = m.area_by_type.map(|a| a.scaled(k * k));
    m.max_tolerance = m.max_tolerance.map(|t| t * k);
    m
}

fn shape_to_metres(mut s: OcctShape, k: f64) -> OcctShape {
    s.measures = s.measures.map(|m| measures_to_metres(m, k));
    s
}

/// Parse the sidecar's stdout (one JSON object) and convert its lengths to
/// metres.
pub fn parse_occt_report(stdout: &str) -> Result<OcctBooleanReport, OcctError> {
    let raw: RawReport = serde_json::from_str(stdout.trim()).map_err(|e| OcctError::BadOutput {
        reason: format!("{e}; output starts {:?}", tail(stdout, 200)),
    })?;
    let k = match raw.length_unit.as_str() {
        "mm" => 1e-3,
        "m" => 1.0,
        other => {
            return Err(OcctError::BadOutput {
                reason: format!("unknown length_unit {other:?}"),
            })
        }
    };
    Ok(OcctBooleanReport {
        occt_version: raw.occt_version,
        op: raw.op,
        integration_eps: raw.integration_eps,
        a: shape_to_metres(raw.a, k),
        b: shape_to_metres(raw.b, k),
        boolean: raw.boolean,
        result: raw.result.map(|m| measures_to_metres(m, k)),
        ours: raw.ours.map(|s| shape_to_metres(s, k)),
        vertex_distance: raw.vertex_distance.map(|mut d| {
            d.ours_to_result.max = d.ours_to_result.max.map(|x| x * k);
            d.result_to_ours.max = d.result_to_ours.max.map(|x| x * k);
            d
        }),
        overlap_lattice: raw.overlap_lattice.map(|mut l| {
            l.box_volume *= k * k * k;
            l.volume *= k * k * k;
            l
        }),
    })
}

fn tail(s: &str, n: usize) -> String {
    let t = s.trim();
    let start = t
        .char_indices()
        .rev()
        .nth(n.saturating_sub(1))
        .map_or(0, |(i, _)| i);
    t[start..].to_string()
}

/// Run `a op b` through OCCT. `a_step` / `b_step` are STEP files; `ours_step`
/// is the kernel's own result, which OCCT then reads and measures alongside
/// its own; with `evidence` the two results are also held against each
/// other point by point ([`VertexDistances`]) and the operands' overlap is
/// estimated by point classification ([`OverlapLattice`]). `timeout` is
/// wall clock: the child is killed when it passes.
pub fn run_occt_boolean(
    bin: &Path,
    op: OcctOp,
    a_step: &Path,
    b_step: &Path,
    ours_step: Option<&Path>,
    evidence: bool,
    timeout: Duration,
) -> Result<OcctBooleanReport, OcctError> {
    let mut cmd = Command::new(bin);
    cmd.arg(op.arg()).arg(a_step).arg(b_step);
    if let Some(ours) = ours_step {
        cmd.arg("--ours").arg(ours);
    }
    if evidence {
        cmd.arg("--evidence");
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| OcctError::Spawn(e.to_string()))?;

    // Drain both pipes while waiting: the STEP translator's progress text on
    // stderr outgrows a pipe buffer on a large file.
    fn drain(pipe: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_end(&mut buf);
            }
            String::from_utf8_lossy(&buf).into_owned()
        })
    }
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(OcctError::TimedOut {
                    secs: timeout.as_secs(),
                });
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(5)),
            Err(e) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(OcctError::Spawn(format!("wait failed: {e}")));
            }
        }
    };
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();
    if !status.success() {
        return Err(OcctError::Failed {
            status: status.to_string(),
            stderr_tail: tail(&stderr, 400),
        });
    }
    parse_occt_report(&stdout)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::ModelBuilder;
    use std::f64::consts::PI;
    use waffle_types::kernel::KernelSolidHandle;

    const SAMPLE: &str = r#"{"occt_version":"7.9.2","length_unit":"mm","integration_eps":1e-09,"op":"cut",
      "a":{"read_ok":true,"read_message":"","measures":{"vertices":8,"edges":12,"wires":6,"faces":6,"shells":1,"solids":1,
        "valid":true,"check":"This shape seems to be valid","volume":1000,"volume_rel_err":0,"area":600,"area_rel_err":0,
        "max_tolerance":1e-07,"faces_by_type":{"plane":6,"cylinder":0,"cone":0,"sphere":0,"torus":0,"other":0},
        "surfaces_by_type":{"plane":6,"cylinder":0,"cone":0,"sphere":0,"torus":0,"other":0},
        "area_by_type":{"plane":600,"cylinder":0,"cone":0,"sphere":0,"torus":0,"other":0},
        "other_surface_classes":{},"unified_faces_by_type":{"plane":6,"cylinder":0,"cone":0,"sphere":0,"torus":0,"other":0}}},
      "b":{"read_ok":false,"read_message":"Error: Problem with reading shape","measures":null},
      "boolean":{"attempted":false,"has_errors":false,"has_warnings":false,"messages":""},
      "result":null,"ours":null}"#;

    #[test]
    fn report_parses_and_converts_millimetres_to_metres() {
        let r = parse_occt_report(SAMPLE).expect("parse");
        assert_eq!(r.occt_version, "7.9.2");
        assert_eq!(r.op, OcctOp::Cut);
        let a = r.a.measures.expect("a measured");
        assert!(a.valid);
        // 1000 mm³ = 1e-6 m³, 600 mm² = 6e-4 m², 1e-7 mm = 1e-10 m.
        assert!((a.volume.unwrap() - 1e-6).abs() < 1e-21);
        assert!((a.area.unwrap() - 6e-4).abs() < 1e-18);
        assert!((a.area_by_type.unwrap().plane - 6e-4).abs() < 1e-18);
        assert!((a.max_tolerance.unwrap() - 1e-10).abs() < 1e-24);
        assert_eq!(a.faces_by_type.plane, 6);
        assert_eq!(a.faces_by_type.total(), 6);
        assert!(!r.b.read_ok);
        assert!(r.b.measures.is_none());
        assert!(!r.boolean.attempted);
        assert!(r.result.is_none() && r.ours.is_none());
        assert!(r.vertex_distance.is_none() && r.overlap_lattice.is_none());

        let with = SAMPLE.replace(
            "\"ours\":null}",
            r#""ours":null,"vertex_distance":{
              "ours_to_result":{"vertices":8,"shells":1,"unmeasured":0,"max":0.25},
              "result_to_ours":{"vertices":0,"shells":1,"unmeasured":0,"max":null}},
              "overlap_lattice":{"per_axis":2,"points":8,"box_volume":1000,"volume":250,
                "both":2,"a_only":1,"b_only":1,"neither":3,"on":1,"failed":0}}"#,
        );
        let r = parse_occt_report(&with).expect("parse");
        let d = r.vertex_distance.unwrap();
        assert_eq!(d.ours_to_result.vertices, 8);
        assert!((d.ours_to_result.max.unwrap() - 0.25e-3).abs() < 1e-18);
        assert_eq!(d.result_to_ours.max, None);
        let l = r.overlap_lattice.unwrap();
        assert_eq!((l.points, l.both, l.on), (8, 2, 1));
        assert!((l.box_volume - 1e-6).abs() < 1e-21 && (l.volume - 0.25e-6).abs() < 1e-21);
    }

    #[test]
    fn unknown_unit_and_garbage_are_typed_errors() {
        let bad_unit = SAMPLE.replace("\"mm\"", "\"furlong\"");
        assert!(matches!(
            parse_occt_report(&bad_unit),
            Err(OcctError::BadOutput { .. })
        ));
        assert!(matches!(
            parse_occt_report("DRAW is running in batch mode"),
            Err(OcctError::BadOutput { .. })
        ));
    }

    #[test]
    fn a_missing_binary_is_a_spawn_error() {
        let r = run_occt_boolean(
            Path::new("/nonexistent/occt_boolean"),
            OcctOp::Union,
            Path::new("a.step"),
            Path::new("b.step"),
            None,
            false,
            Duration::from_secs(5),
        );
        assert!(matches!(r, Err(OcctError::Spawn(_))), "{r:?}");
    }

    /// Two kernel-v2 solids (no boolean yet) and their STEP exports on disk.
    struct Operands {
        builder: ModelBuilder,
        dir: tempfile::TempDir,
        a: KernelSolidHandle,
        b: KernelSolidHandle,
    }

    impl Operands {
        fn step(&mut self, handle: &KernelSolidHandle, name: &str) -> PathBuf {
            let text = self
                .builder
                .kernel_mut()
                .export_step(handle, name)
                .expect("STEP export");
            let path = self.dir.path().join(name);
            std::fs::write(&path, text).expect("write STEP");
            path
        }

        fn run(&mut self, bin: &Path, op: OcctOp) -> OcctBooleanReport {
            let (a, b) = (self.a.clone(), self.b.clone());
            let pa = self.step(&a, "a.step");
            let pb = self.step(&b, "b.step");
            run_occt_boolean(bin, op, &pa, &pb, None, false, Duration::from_secs(120))
                .expect("OCCT sidecar run")
        }
    }

    fn rel(got: f64, want: f64) -> f64 {
        (got - want).abs() / want.abs()
    }

    /// A 10 mm cube at the origin and a second one shifted by 5 mm on every
    /// axis: every volume below is an exact rational.
    fn two_boxes() -> Operands {
        let mut b = ModelBuilder::kernel_v2();
        b.rect_sketch("sa", [0.0; 3], [0.0, 0.0, 1.0], 0.0, 0.0, 0.010, 0.010)
            .unwrap();
        b.extrude_no_merge("a", "sa", 0.010).unwrap();
        b.rect_sketch(
            "sb",
            [0.0, 0.0, 0.005],
            [0.0, 0.0, 1.0],
            0.005,
            0.005,
            0.010,
            0.010,
        )
        .unwrap();
        b.extrude_no_merge("b", "sb", 0.010).unwrap();
        let (a, bb) = (b.solid_handle("a").unwrap(), b.solid_handle("b").unwrap());
        Operands {
            builder: b,
            dir: tempfile::tempdir().unwrap(),
            a,
            b: bb,
        }
    }

    /// The boolean takes its operands as read. `unifysamedom`, which the
    /// census runs, leaves its input changed: run on the operand itself, it
    /// made OCCT's union of these two solids (corpus case R0050, boolean
    /// step 1 — ten faces with two torus faces, and a three-face torus
    /// segment) come out `BRepCheck_NotClosed` with a fifth of its volume
    /// missing. A bare `bfuse` of the two files gives one valid solid of
    /// 1438.127044 m³, and that is what the sidecar must report: every
    /// measure is taken on a deep copy.
    #[test]
    fn measuring_the_operands_does_not_change_the_boolean() {
        let Some(bin) = occt_boolean_bin() else {
            return;
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/occt");
        let r = run_occt_boolean(
            &bin,
            OcctOp::Union,
            &dir.join("r0050_step1_a.step"),
            &dir.join("r0050_step1_b.step"),
            None,
            false,
            Duration::from_secs(300),
        )
        .expect("the sidecar runs");
        // The measures that used to disturb the boolean are still taken.
        for shape in [&r.a, &r.b] {
            let m = shape.measures.as_ref().expect("operand measured");
            assert!(shape.read_ok && m.valid, "{}", m.check);
            assert!(m.unified_faces_by_type.is_some());
        }
        assert!(r.boolean.attempted && !r.boolean.has_errors);
        let m = r.result.expect("result");
        assert!(m.valid, "{}", m.check);
        assert_eq!(m.solids, 1);
        let volume = m.volume.expect("volume");
        assert!(
            rel(volume, 1_438.127_044_409_882_8) < 1e-9,
            "union volume {volume}"
        );
    }

    /// The first cube handed in as "the kernel's result" of the union: its
    /// corner at (10, 10, 10) mm is the second cube's centre, 5 mm inside the
    /// union; the union's far corner (15, 15, 15) is 5·√3 mm from the cube.
    /// The cubes share the 5 mm cube [5, 10]³: every lattice point is in both.
    #[test]
    fn evidence_reads_the_boundary_distances_and_the_overlap() {
        let Some(bin) = occt_boolean_bin() else {
            return;
        };
        let mut ops = two_boxes();
        let (a, b) = (ops.a.clone(), ops.b.clone());
        let pa = ops.step(&a, "a.step");
        let pb = ops.step(&b, "b.step");
        let run = |evidence: bool| {
            run_occt_boolean(
                &bin,
                OcctOp::Union,
                &pa,
                &pb,
                Some(&pa),
                evidence,
                Duration::from_secs(120),
            )
            .expect("OCCT sidecar run")
        };
        let plain = run(false);
        assert!(plain.vertex_distance.is_none() && plain.overlap_lattice.is_none());

        let r = run(true);
        let d = r.vertex_distance.expect("asked for");
        let near = d.ours_to_result;
        assert_eq!((near.vertices, near.shells, near.unmeasured), (8, 1, 0));
        assert!((near.max.unwrap() - 0.005).abs() < 1e-12, "{d:?}");
        assert_eq!(d.result_to_ours.unmeasured, 0);
        assert!(
            (d.result_to_ours.max.unwrap() - 0.005 * 3f64.sqrt()).abs() < 1e-12,
            "{d:?}"
        );

        let l = r.overlap_lattice.expect("asked for");
        assert_eq!((l.per_axis, l.points), (20, 8000));
        assert_eq!((l.both, l.on, l.failed), (8000, 0, 0), "{l:?}");
        // The box is the bounding boxes' intersection, which OCCT pads by
        // the shapes' tolerance.
        assert!(rel(l.volume, 125.0e-9) < 1e-6, "{l:?}");
    }

    #[test]
    fn two_overlapping_boxes_have_the_exact_volumes() {
        let Some(bin) = occt_boolean_bin() else {
            return;
        };
        let mut ops = two_boxes();
        // mm³: each cube 1000, the overlap 5³ = 125.
        for (op, want_mm3, want_area_mm2) in [
            (OcctOp::Union, 1875.0, 1050.0),
            (OcctOp::Cut, 875.0, 600.0),
            (OcctOp::Intersect, 125.0, 150.0),
        ] {
            let r = ops.run(&bin, op);
            for (name, shape) in [("a", &r.a), ("b", &r.b)] {
                let m = shape.measures.as_ref().expect("operand measured");
                assert!(shape.read_ok && m.valid, "{name}: {}", m.check);
                assert!(rel(m.volume.unwrap(), 1000.0e-9) < 1e-12, "{name} volume");
                assert!(rel(m.area.unwrap(), 600.0e-6) < 1e-12, "{name} area");
                assert_eq!(m.solids, 1);
                assert_eq!(m.faces_by_type.plane, 6);
                assert_eq!(m.faces_by_type.total(), 6);
            }
            assert!(r.boolean.attempted && !r.boolean.has_errors, "{op:?}");
            let m = r.result.expect("result");
            assert!(m.valid, "{op:?}: {}", m.check);
            assert!(
                rel(m.volume.unwrap(), want_mm3 * 1e-9) < 1e-12,
                "{op:?} volume {:?}",
                m.volume
            );
            assert!(
                rel(m.area.unwrap(), want_area_mm2 * 1e-6) < 1e-12,
                "{op:?} area {:?}",
                m.area
            );
            assert_eq!(m.solids, 1, "{op:?}");
            let unified = m.unified_faces_by_type.expect("unified census");
            assert_eq!(unified.total(), unified.plane, "{op:?}: planes only");
            // A cube with a corner cube removed has 9 faces, the union of two
            // cubes offset along the diagonal 12, their common part 6.
            let want_faces = match op {
                OcctOp::Union => 12,
                OcctOp::Cut => 9,
                OcctOp::Intersect => 6,
            };
            assert_eq!(unified.plane, want_faces, "{op:?}");
            // Every one of those faces lies on its own plane: the three
            // planes of the notch are the second cube's, 5 mm inside.
            assert_eq!(m.surfaces_by_type, unified, "{op:?}");
        }
    }

    #[test]
    fn box_minus_cylinder_is_the_box_less_the_bore() {
        let Some(bin) = occt_boolean_bin() else {
            return;
        };
        // A 10 mm cube and a 3 mm-radius cylinder through its middle along
        // z, standing 5 mm proud at both ends.
        let mut b = ModelBuilder::kernel_v2();
        b.rect_sketch("sa", [0.0; 3], [0.0, 0.0, 1.0], 0.0, 0.0, 0.010, 0.010)
            .unwrap();
        b.extrude_no_merge("a", "sa", 0.010).unwrap();
        b.true_circle_sketch(
            "sb",
            [0.0, 0.0, -0.005],
            [0.0, 0.0, 1.0],
            0.005,
            0.005,
            0.003,
        )
        .unwrap();
        b.extrude_no_merge("b", "sb", 0.020).unwrap();
        let (a, bb) = (b.solid_handle("a").unwrap(), b.solid_handle("b").unwrap());
        let mut ops = Operands {
            builder: b,
            dir: tempfile::tempdir().unwrap(),
            a,
            b: bb,
        };

        let r = ops.run(&bin, OcctOp::Cut);
        let cyl = r.b.measures.as_ref().expect("cylinder measured");
        assert!(r.b.read_ok && cyl.valid, "{}", cyl.check);
        assert!(rel(cyl.volume.unwrap(), PI * 9.0 * 20.0 * 1e-9) < 1e-12);
        assert_eq!(cyl.unified_faces_by_type.unwrap().cylinder, 1);
        assert_eq!(cyl.unified_faces_by_type.unwrap().plane, 2);
        assert_eq!(
            (cyl.surfaces_by_type.cylinder, cyl.surfaces_by_type.plane),
            (1, 2)
        );

        assert!(r.boolean.attempted && !r.boolean.has_errors);
        let m = r.result.expect("result");
        assert!(m.valid, "{}", m.check);
        let want_volume = (1000.0 - PI * 9.0 * 10.0) * 1e-9;
        // Six square faces, two of them less the bore's disc, plus the bore.
        let want_area = (600.0 - 2.0 * PI * 9.0 + 2.0 * PI * 3.0 * 10.0) * 1e-6;
        assert!(
            rel(m.volume.unwrap(), want_volume) < 1e-12,
            "{:?}",
            m.volume
        );
        assert!(rel(m.area.unwrap(), want_area) < 1e-12, "{:?}", m.area);
        let unified = m.unified_faces_by_type.expect("unified census");
        assert_eq!((unified.plane, unified.cylinder), (6, 1));
        assert_eq!(unified.total(), 7);
        assert_eq!(m.surfaces_by_type, unified);
        let areas = m.area_by_type.expect("area census");
        assert!(rel(areas.cylinder, 2.0 * PI * 3.0 * 10.0 * 1e-6) < 1e-12);

        // The common part is the bore itself.
        let r = ops.run(&bin, OcctOp::Intersect);
        let m = r.result.expect("result");
        assert!(rel(m.volume.unwrap(), PI * 9.0 * 10.0 * 1e-9) < 1e-12);
    }
}
