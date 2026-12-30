//! A `Kernel` that records every boolean it is asked for — both operands and
//! the result, as STEP text and as the kernel's own measures — and otherwise
//! passes every call through unchanged.
//!
//! It is how the OCCT parity oracle (kernel 1.0 gate 1.4,
//! [`crate::assay::occt_parity`]) obtains the operands of each boolean STEP of
//! a document. A feature's boolean operands are not feature outputs: an
//! extrude that cuts builds its tool inside the step, and a consumed target
//! is gone afterwards. The one place every boolean of every feature passes
//! through is the `Kernel` trait (`modeling_ops::boolean::execute_boolean`
//! is the only caller of the six boolean methods), so that is where the
//! recorder sits. The kernel under it is not modified and not asked anything
//! it would not be asked by an export or a measurement.
//!
//! **Every trait method must be delegated.** The four traits carry default
//! bodies (typed `NotSupported`), so a method this wrapper forgot would
//! compile and silently answer for the kernel. The test
//! `every_trait_method_is_delegated` reads the trait declarations and this
//! file and fails on the first method without a body here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use modeling_ops::KernelBundle;
use serde::{Deserialize, Serialize};
use waffle_types::kernel::*;

use crate::occt_sidecar::{AreaCensus, FaceCensus, OcctOp};

/// The kernel's OWN measures of a set of solids (one operand, or every body
/// of a result), in metres.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct KernelMeasures {
    /// Number of solids measured.
    pub solids: usize,
    /// Exact B-Rep volume, summed (`KernelIntrospect::solid_volume`); `None`
    /// when the kernel could not integrate one of the solids.
    pub volume: Option<f64>,
    /// Exact surface area, summed (`KernelIntrospect::solid_surface_area`).
    pub area: Option<f64>,
    /// The kernel's own words when a volume or area was refused.
    pub unmeasured: Vec<String>,
    pub faces: usize,
    /// Faces per surface type, one count per kernel face.
    pub faces_by_type: FaceCensus,
    /// Face area per surface type; `None` when a face reported no area.
    pub area_by_type: Option<AreaCensus>,
}

/// One shape of a recorded boolean: its STEP text and the kernel's measures.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeCapture {
    /// `Kernel::export_step_bodies` of the solids, or the kernel's refusal.
    pub step: Result<String, String>,
    pub measures: KernelMeasures,
}

/// What the kernel answered.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultCapture {
    /// One or more bodies.
    Solids(ShapeCapture),
    /// `KernelError::BooleanEmptyResult`: no material remains. The engine
    /// treats it as a legitimate outcome of a cut or an intersect.
    Empty,
    /// Any other error, in the kernel's words.
    Error(String),
}

/// One boolean the kernel was asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct BooleanCall {
    /// Position among the booleans of this replay, from 0.
    pub index: usize,
    pub op: OcctOp,
    /// The feature whose step asked for it (its uuid as a `u128`), when the
    /// engine had installed one.
    pub feature: Option<u128>,
    /// Operand A — the target.
    pub a: ShapeCapture,
    /// Operand B — the tool.
    pub b: ShapeCapture,
    pub result: ResultCapture,
    /// Wall time the recording itself took (exports and measures).
    pub capture_secs: f64,
}

/// The shared log a [`RecordingKernel`] appends to.
pub type BooleanLog = Arc<Mutex<Vec<BooleanCall>>>;

/// See the module docs.
pub struct RecordingKernel {
    inner: Box<dyn KernelBundle>,
    log: BooleanLog,
    seed: Option<ConstructSeed>,
}

impl RecordingKernel {
    /// Wrap `inner`; the returned log fills as booleans run.
    pub fn new(inner: Box<dyn KernelBundle>) -> (Self, BooleanLog) {
        let log: BooleanLog = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                inner,
                log: Arc::clone(&log),
                seed: None,
            },
            log,
        )
    }

    /// kernel-v2 under the recorder.
    pub fn kernel_v2() -> (Self, BooleanLog) {
        Self::new(Box::new(crate::kv2_adapter::KernelV2Adapter::new()))
    }

    fn measure(&self, solids: &[KernelSolidHandle]) -> KernelMeasures {
        let k = self.inner.as_introspect();
        let mut m = KernelMeasures {
            solids: solids.len(),
            ..KernelMeasures::default()
        };
        let (mut volume, mut area) = (Some(0.0f64), Some(0.0f64));
        let mut by_type = Some(AreaCensus::default());
        for s in solids {
            match k.solid_volume(s) {
                Ok(v) => volume = volume.map(|acc| acc + v),
                Err(e) => {
                    volume = None;
                    m.unmeasured.push(format!("volume: {e}"));
                }
            }
            match k.solid_surface_area(s) {
                Ok(a) => area = area.map(|acc| acc + a),
                Err(e) => {
                    area = None;
                    m.unmeasured.push(format!("area: {e}"));
                }
            }
            for (_, sig) in k.compute_all_signatures(s, TopoKind::Face) {
                m.faces += 1;
                let (count, sum): (&mut usize, fn(&mut AreaCensus) -> &mut f64) =
                    match sig.surface_type.as_deref() {
                        Some("planar") => (&mut m.faces_by_type.plane, |a| &mut a.plane),
                        Some("cylindrical") => (&mut m.faces_by_type.cylinder, |a| &mut a.cylinder),
                        Some("conical") => (&mut m.faces_by_type.cone, |a| &mut a.cone),
                        Some("spherical") => (&mut m.faces_by_type.sphere, |a| &mut a.sphere),
                        Some("toroidal") => (&mut m.faces_by_type.torus, |a| &mut a.torus),
                        _ => (&mut m.faces_by_type.other, |a| &mut a.other),
                    };
                *count += 1;
                match (sig.area, by_type.as_mut()) {
                    (Some(a), Some(census)) => *sum(census) += a,
                    _ => by_type = None,
                }
            }
        }
        m.volume = volume;
        m.area = area;
        m.area_by_type = by_type;
        m
    }

    fn capture(&mut self, solids: &[KernelSolidHandle], file_name: &str) -> ShapeCapture {
        let bodies: Vec<StepExportBody> = solids
            .iter()
            .enumerate()
            .map(|(i, h)| StepExportBody {
                handle: h.clone(),
                name: format!("Body {}", i + 1),
                placement: None,
            })
            .collect();
        let step = self
            .inner
            .export_step_bodies(&bodies, file_name)
            .map_err(|e| e.to_string());
        ShapeCapture {
            step,
            measures: self.measure(solids),
        }
    }

    /// Record `a op b`: capture the operands BEFORE the kernel runs (a
    /// boolean may consume them), run `run` on the wrapped kernel, capture
    /// what it answered, and hand that answer back untouched.
    fn recorded(
        &mut self,
        op: OcctOp,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
        run: impl FnOnce(&mut dyn KernelBundle) -> Result<Vec<KernelSolidHandle>, KernelError>,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        let t0 = Instant::now();
        let cap_a = self.capture(std::slice::from_ref(a), "a.step");
        let cap_b = self.capture(std::slice::from_ref(b), "b.step");
        let before = t0.elapsed();

        let answer = run(self.inner.as_mut());

        let t1 = Instant::now();
        let result = match &answer {
            Ok(solids) => ResultCapture::Solids(self.capture(solids, "result.step")),
            Err(KernelError::BooleanEmptyResult) => ResultCapture::Empty,
            Err(e) => ResultCapture::Error(e.to_string()),
        };
        let capture_secs = (before + t1.elapsed()).as_secs_f64();
        if let Ok(mut log) = self.log.lock() {
            let index = log.len();
            log.push(BooleanCall {
                index,
                op,
                feature: self.seed.map(ConstructSeed::as_u128),
                a: cap_a,
                b: cap_b,
                result,
                capture_secs,
            });
        }
        answer
    }
}

impl Kernel for RecordingKernel {
    fn extrude_face(
        &mut self,
        face: KernelId,
        direction: [f64; 3],
        depth: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.extrude_face(face, direction, depth)
    }

    fn revolve_face(
        &mut self,
        face: KernelId,
        axis_origin: [f64; 3],
        axis_direction: [f64; 3],
        angle: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner
            .revolve_face(face, axis_origin, axis_direction, angle)
    }

    fn boolean_union(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.recorded(OcctOp::Union, a, b, |k| {
            k.boolean_union(a, b).map(|h| vec![h])
        })
        .map(|mut v| v.remove(0))
    }

    fn boolean_subtract(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.recorded(OcctOp::Cut, a, b, |k| {
            k.boolean_subtract(a, b).map(|h| vec![h])
        })
        .map(|mut v| v.remove(0))
    }

    fn boolean_intersect(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.recorded(OcctOp::Intersect, a, b, |k| {
            k.boolean_intersect(a, b).map(|h| vec![h])
        })
        .map(|mut v| v.remove(0))
    }

    fn boolean_union_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.recorded(OcctOp::Union, a, b, |k| k.boolean_union_multi(a, b))
    }

    fn boolean_subtract_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.recorded(OcctOp::Cut, a, b, |k| k.boolean_subtract_multi(a, b))
    }

    fn boolean_intersect_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.recorded(OcctOp::Intersect, a, b, |k| k.boolean_intersect_multi(a, b))
    }

    fn fillet_edges(
        &mut self,
        solid: &KernelSolidHandle,
        edges: &[KernelId],
        radius: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.fillet_edges(solid, edges, radius)
    }

    fn chamfer_edges(
        &mut self,
        solid: &KernelSolidHandle,
        edges: &[KernelId],
        distance: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.chamfer_edges(solid, edges, distance)
    }

    fn shell(
        &mut self,
        solid: &KernelSolidHandle,
        faces_to_remove: &[KernelId],
        thickness: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.shell(solid, faces_to_remove, thickness)
    }

    fn tessellate(
        &mut self,
        solid: &KernelSolidHandle,
        tolerance: f64,
    ) -> Result<RenderMesh, KernelError> {
        self.inner.tessellate(solid, tolerance)
    }

    fn extract_edges(
        &mut self,
        solid: &KernelSolidHandle,
        tolerance: f64,
    ) -> Result<EdgeRenderData, KernelError> {
        self.inner.extract_edges(solid, tolerance)
    }

    fn import_body(&mut self, data: &ImportedBodyData) -> Result<KernelSolidHandle, KernelError> {
        self.inner.import_body(data)
    }

    fn import_analytic_shell(
        &mut self,
        shell: &AnalyticShellData,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.import_analytic_shell(shell)
    }

    fn transform_body(
        &mut self,
        solid: &KernelSolidHandle,
        placement: &RigidPlacement,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.transform_body(solid, placement)
    }

    fn mirror_body(
        &mut self,
        solid: &KernelSolidHandle,
        plane: &MirrorPlane,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.mirror_body(solid, plane)
    }

    fn export_step(
        &mut self,
        solid: &KernelSolidHandle,
        file_name: &str,
    ) -> Result<String, KernelError> {
        self.inner.export_step(solid, file_name)
    }

    fn export_step_bodies(
        &mut self,
        bodies: &[StepExportBody],
        file_name: &str,
    ) -> Result<String, KernelError> {
        self.inner.export_step_bodies(bodies, file_name)
    }

    fn make_faces_from_profiles(
        &mut self,
        profiles: &[ClosedProfile],
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
        positions: &HashMap<u32, (f64, f64)>,
    ) -> Result<Vec<KernelId>, KernelError> {
        self.inner.make_faces_from_profiles(
            profiles,
            plane_origin,
            plane_normal,
            plane_x_axis,
            positions,
        )
    }

    fn make_face_from_region(
        &mut self,
        region: &waffle_types::Region,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
    ) -> Result<KernelId, KernelError> {
        self.inner
            .make_face_from_region(region, plane_origin, plane_normal, plane_x_axis)
    }

    fn pipe(
        &mut self,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
        path: &[PipePathSegment],
        radius: f64,
        inner_radius: Option<f64>,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.pipe(
            plane_origin,
            plane_normal,
            plane_x_axis,
            path,
            radius,
            inner_radius,
        )
    }

    fn sweep(
        &mut self,
        section: &SweepSection,
        path: &waffle_types::sketch3d::Chain3d,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.inner.sweep(section, path)
    }

    fn set_construct_seed(&mut self, seed: Option<ConstructSeed>) -> Option<ConstructSeed> {
        // The engine installs each feature's id as the seed of its step
        // (`feature_engine::rebuild`), which is how a recorded boolean is
        // attributed to the feature that asked for it.
        self.seed = seed;
        self.inner.set_construct_seed(seed)
    }
}

impl KernelIntrospect for RecordingKernel {
    fn list_faces(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        self.inner.list_faces(solid)
    }

    fn list_edges(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        self.inner.list_edges(solid)
    }

    fn list_vertices(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        self.inner.list_vertices(solid)
    }

    fn face_edges(&self, face: KernelId) -> Vec<KernelId> {
        self.inner.face_edges(face)
    }

    fn edge_faces(&self, edge: KernelId) -> Vec<KernelId> {
        self.inner.edge_faces(edge)
    }

    fn edge_vertices(&self, edge: KernelId) -> (KernelId, KernelId) {
        self.inner.edge_vertices(edge)
    }

    fn edge_polyline(&self, edge: KernelId) -> Vec<[f64; 3]> {
        self.inner.edge_polyline(edge)
    }

    fn face_neighbors(&self, face: KernelId) -> Vec<KernelId> {
        self.inner.face_neighbors(face)
    }

    fn compute_signature(&self, entity: KernelId, kind: TopoKind) -> TopoSignature {
        self.inner.compute_signature(entity, kind)
    }

    fn compute_all_signatures(
        &self,
        solid: &KernelSolidHandle,
        kind: TopoKind,
    ) -> Vec<(KernelId, TopoSignature)> {
        self.inner.compute_all_signatures(solid, kind)
    }

    fn solid_is_exact(&self, solid: &KernelSolidHandle) -> bool {
        self.inner.solid_is_exact(solid)
    }

    fn solid_volume(&self, solid: &KernelSolidHandle) -> Result<f64, KernelError> {
        self.inner.solid_volume(solid)
    }

    fn solid_aabb(&self, solid: &KernelSolidHandle) -> Option<([f64; 3], [f64; 3])> {
        self.inner.solid_aabb(solid)
    }

    fn solid_extent_along(
        &self,
        solid: &KernelSolidHandle,
        direction: [f64; 3],
    ) -> Option<(f64, f64)> {
        self.inner.solid_extent_along(solid, direction)
    }

    fn surface_conformance(
        &self,
        solid: &KernelSolidHandle,
    ) -> Result<SurfaceConformance, KernelError> {
        self.inner.surface_conformance(solid)
    }

    fn mesh_conformance(&self, solid: &KernelSolidHandle) -> Result<MeshConformance, KernelError> {
        self.inner.mesh_conformance(solid)
    }

    fn solid_surface_area(&self, solid: &KernelSolidHandle) -> Result<f64, KernelError> {
        self.inner.solid_surface_area(solid)
    }

    fn entity_axis(&self, entity: KernelId, kind: TopoKind) -> Option<EntityAxis> {
        self.inner.entity_axis(entity, kind)
    }

    fn face_provenance(&self, face: KernelId) -> Option<FaceProvenance> {
        self.inner.face_provenance(face)
    }

    fn entity_pid(&self, entity: KernelId, kind: TopoKind) -> Option<EntityPid> {
        self.inner.entity_pid(entity, kind)
    }

    fn all_entity_pids(
        &self,
        solid: &KernelSolidHandle,
        kind: TopoKind,
    ) -> Vec<(KernelId, EntityPid)> {
        self.inner.all_entity_pids(solid, kind)
    }
}

impl KernelProjection for RecordingKernel {
    fn project(
        &self,
        solid: &KernelSolidHandle,
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<ViewGeometry, KernelError> {
        self.inner.project(solid, view, opts)
    }

    fn project_bodies(
        &self,
        bodies: &[ProjectionBody],
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<ViewGeometry, KernelError> {
        self.inner.project_bodies(bodies, view, opts)
    }

    fn section_with_plane(
        &mut self,
        solid: &KernelSolidHandle,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
    ) -> Result<SectionResult, KernelError> {
        self.inner
            .section_with_plane(solid, plane_origin, plane_normal)
    }

    fn release_section_cut(&mut self, cut: &KernelSolidHandle) -> Result<(), KernelError> {
        self.inner.release_section_cut(cut)
    }

    fn export_dxf_with_declines(
        &self,
        bodies: &[ProjectionBody],
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<(String, ProjectionDeclines), KernelError> {
        self.inner.export_dxf_with_declines(bodies, view, opts)
    }

    fn export_dxf(
        &self,
        bodies: &[ProjectionBody],
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<String, KernelError> {
        self.inner.export_dxf(bodies, view, opts)
    }
}

impl KernelMeasure for RecordingKernel {
    fn distance(
        &self,
        a: &MeasureEntity,
        b: &MeasureEntity,
        opts: &DistanceOpts,
    ) -> Result<Distance, KernelError> {
        self.inner.distance(a, b, opts)
    }

    fn interference(
        &self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Interference, KernelError> {
        self.inner.interference(a, b)
    }

    fn mass_properties(
        &self,
        solid: &KernelSolidHandle,
        density: Option<f64>,
    ) -> Result<MassProperties, KernelError> {
        self.inner.mass_properties(solid, density)
    }

    fn edge_length(&self, edge: KernelId) -> Result<EdgeLength, KernelError> {
        self.inner.edge_length(edge)
    }

    fn thickness(
        &self,
        solid: &KernelSolidHandle,
        opts: &ThicknessOpts,
    ) -> Result<Thickness, KernelError> {
        self.inner.thickness(solid, opts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::assay::geometry_hash::live_geometry_hash;
    use crate::workflow::ModelBuilder;
    use std::collections::BTreeSet;

    /// `fn` names declared directly inside `head … \n}\n` of `src`.
    fn fn_names(src: &str, head: &str) -> BTreeSet<String> {
        let start = src
            .find(head)
            .unwrap_or_else(|| panic!("`{head}` not found"));
        let body = &src[start..];
        let end = body.find("\n}\n").expect("block end");
        body[..end]
            .lines()
            .filter_map(|l| l.strip_prefix("    fn "))
            .map(|l| {
                l.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn every_trait_method_is_delegated() {
        let traits = include_str!("../../waffle-types/src/kernel/traits.rs");
        let projection = include_str!("../../waffle-types/src/kernel/projection.rs");
        let measure = include_str!("../../waffle-types/src/kernel/measure.rs");
        let me = include_str!("recording_kernel.rs");
        let mut total = 0;
        for (src, name) in [
            (traits, "Kernel"),
            (traits, "KernelIntrospect"),
            (projection, "KernelProjection"),
            (measure, "KernelMeasure"),
        ] {
            let declared = fn_names(src, &format!("pub trait {name} {{"));
            let delegated = fn_names(me, &format!("impl {name} for RecordingKernel {{"));
            assert!(!declared.is_empty(), "{name}: no methods found");
            let missing: Vec<_> = declared.difference(&delegated).collect();
            assert!(
                missing.is_empty(),
                "RecordingKernel does not delegate {name}::{missing:?} — a default \
                 body would answer in the kernel's place"
            );
            total += declared.len();
        }
        // Kernel 24, KernelIntrospect 21, KernelProjection 6, KernelMeasure 5.
        assert!(total >= 56, "trait scan found only {total} methods");
    }

    fn two_boxes(b: &mut ModelBuilder) {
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
    }

    #[test]
    fn a_boolean_is_recorded_with_operands_result_and_feature() {
        let (kernel, log) = RecordingKernel::kernel_v2();
        let mut b = ModelBuilder::with_kernel(Box::new(kernel));
        two_boxes(&mut b);
        assert!(log.lock().unwrap().is_empty(), "no boolean yet");
        let cut = b.boolean_subtract("cut", "a", "b").unwrap();

        let calls = log.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        let c = &calls[0];
        assert_eq!((c.index, c.op), (0, OcctOp::Cut));
        assert_eq!(c.feature, Some(cut.as_u128()));
        for cap in [&c.a, &c.b] {
            let m = &cap.measures;
            assert_eq!((m.solids, m.faces, m.faces_by_type.plane), (1, 6, 6));
            assert!((m.volume.unwrap() - 1e-6).abs() < 1e-18);
            assert!((m.area.unwrap() - 6e-4).abs() < 1e-15);
            assert!((m.area_by_type.unwrap().plane - 6e-4).abs() < 1e-15);
            assert!(m.unmeasured.is_empty());
            let step = cap.step.as_ref().expect("operand STEP");
            assert!(step.starts_with("ISO-10303-21;") && step.contains("MANIFOLD_SOLID_BREP"));
        }
        let ResultCapture::Solids(r) = &c.result else {
            panic!("expected solids, got {:?}", c.result);
        };
        // A 10 mm cube less a 5 mm corner cube: 875 mm³, nine faces.
        assert!((r.measures.volume.unwrap() - 875e-9).abs() < 1e-18);
        assert_eq!((r.measures.solids, r.measures.faces), (1, 9));
        assert!(r.step.is_ok());
    }

    #[test]
    fn an_empty_result_is_recorded_as_empty() {
        let (kernel, log) = RecordingKernel::kernel_v2();
        let mut b = ModelBuilder::with_kernel(Box::new(kernel));
        b.rect_sketch("sa", [0.0; 3], [0.0, 0.0, 1.0], 0.0, 0.0, 0.010, 0.010)
            .unwrap();
        b.extrude_no_merge("a", "sa", 0.010).unwrap();
        b.rect_sketch("sb", [0.0; 3], [0.0, 0.0, 1.0], 0.050, 0.050, 0.010, 0.010)
            .unwrap();
        b.extrude_no_merge("b", "sb", 0.010).unwrap();
        // Disjoint operands: nothing in common.
        let _ = b.boolean_intersect("common", "a", "b");
        let calls = log.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].result, ResultCapture::Empty);
    }

    /// The recorder must not move the model: the same document built on the
    /// bare kernel and under the recorder has bit-identical live geometry.
    #[test]
    fn recording_leaves_the_geometry_bit_identical() {
        let mut plain = ModelBuilder::kernel_v2();
        two_boxes(&mut plain);
        plain.boolean_union("u", "a", "b").unwrap();

        let (kernel, log) = RecordingKernel::kernel_v2();
        let mut recorded = ModelBuilder::with_kernel(Box::new(kernel));
        two_boxes(&mut recorded);
        recorded.boolean_union("u", "a", "b").unwrap();

        assert_eq!(log.lock().unwrap().len(), 1);
        assert_eq!(live_geometry_hash(&plain), live_geometry_hash(&recorded));
    }
}
