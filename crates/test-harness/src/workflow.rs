//! ModelBuilder — fluent API for scripting CAD workflows in tests.
//!
//! Wraps `wasm_bridge::dispatch()` to test the real dispatch path, not a simulation.
//! All methods accept string names instead of UUIDs for readability.

use std::collections::HashMap;

use feature_engine::types::*;
use modeling_ops::types::OpResult;
use modeling_ops::KernelBundle;
use uuid::Uuid;
use waffle_types::kernel::MockKernel;
use waffle_types::kernel::{KernelSolidHandle, RenderMesh};
use waffle_types::Role;
use waffle_types::*;
use wasm_bridge::messages::*;
use wasm_bridge::EngineState;

use crate::helpers::*;
use crate::oracle;
use crate::stl;

/// Concatenate several body meshes into one (offsetting indices and face
/// ranges). The signed volume of the merged mesh equals the sum of the parts,
/// and its bbox is their union — so oracles see the aggregate geometry of a
/// multi-body result.
pub(crate) fn merge_meshes(parts: Vec<RenderMesh>) -> RenderMesh {
    let mut out = RenderMesh {
        vertices: Vec::new(),
        normals: Vec::new(),
        indices: Vec::new(),
        face_ranges: Vec::new(),
    };
    for m in parts {
        let vbase = (out.vertices.len() / 3) as u32;
        let ibase = out.indices.len() as u32;
        out.vertices.extend_from_slice(&m.vertices);
        out.normals.extend_from_slice(&m.normals);
        out.indices.extend(m.indices.iter().map(|i| i + vbase));
        for mut r in m.face_ranges {
            r.start_index += ibase;
            r.end_index += ibase;
            out.face_ranges.push(r);
        }
    }
    out
}

/// A fluent builder for constructing and verifying CAD models in tests.
///
/// Wraps `EngineState` + `KernelBundle` and provides named-feature access,
/// sketch lifecycle management, and inline assertions.
pub struct ModelBuilder {
    pub state: EngineState,
    pub(crate) kernel: Box<dyn KernelBundle>,
    named_features: HashMap<String, Uuid>,
    history: Vec<(String, String)>,
    auto_check: bool,
}

impl ModelBuilder {
    /// Create a new ModelBuilder with MockKernel (deterministic, fast).
    pub fn mock() -> Self {
        Self {
            state: EngineState::new(),
            kernel: Box::new(MockKernel::new()),
            named_features: HashMap::new(),
            history: Vec::new(),
            auto_check: false,
        }
    }

    /// Create a new ModelBuilder backed by kernel-v2 through the legacy-trait
    /// adapter ([`crate::kv2_adapter::KernelV2Adapter`], PR-KV4). Unsupported
    /// operations surface as loud `KernelError::NotSupported` engine errors.
    pub fn kernel_v2() -> Self {
        Self {
            state: EngineState::new(),
            kernel: Box::new(crate::kv2_adapter::KernelV2Adapter::new()),
            named_features: HashMap::new(),
            history: Vec::new(),
            auto_check: false,
        }
    }

    /// Create a new ModelBuilder on a caller-supplied kernel — a wrapper
    /// around the production kernel such as
    /// [`crate::recording_kernel::RecordingKernel`], which observes the calls
    /// a document makes without changing them.
    pub fn with_kernel(kernel: Box<dyn KernelBundle>) -> Self {
        Self {
            state: EngineState::new(),
            kernel,
            named_features: HashMap::new(),
            history: Vec::new(),
            auto_check: false,
        }
    }

    /// Enable auto-checking: after every operation, verify no engine errors.
    pub fn with_auto_check(mut self) -> Self {
        self.auto_check = true;
        self
    }

    // ── Sketch Shortcuts ────────────────────────────────────────────────

    /// Create a rectangular sketch in one call (BeginSketch → entities → FinishSketch).
    #[allow(clippy::too_many_arguments)]
    pub fn rect_sketch(
        &mut self,
        name: &str,
        origin: [f64; 3],
        normal: [f64; 3],
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Result<Uuid, HarnessError> {
        self.rect_sketch_oriented(name, origin, normal, None, x, y, w, h)
    }

    /// [`Self::rect_sketch`] with the sketch's own +x direction
    /// (`Sketch.plane_x_axis`), so a fixture can pin where sketch (x, y)
    /// lands in the world instead of taking the derived basis.
    #[allow(clippy::too_many_arguments)]
    pub fn rect_sketch_oriented(
        &mut self,
        name: &str,
        origin: [f64; 3],
        normal: [f64; 3],
        x_axis: Option<[f64; 3]>,
        x: f64,
        y: f64,
        w: f64,
        h: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;

        let plane = datum_plane_ref(Uuid::new_v4());
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::BeginSketch { plane },
            self.kernel.as_mut(),
        );

        let (entities, positions, profiles) = rect_profile(x, y, w, h);
        for entity in entities {
            wasm_bridge::dispatch(
                &mut self.state,
                UiToEngine::AddSketchEntity { entity },
                self.kernel.as_mut(),
            );
        }

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::FinishSketch {
                provenance: None,
                solved_positions: positions,
                solved_profiles: profiles,
                plane_origin: origin,
                plane_normal: normal,
                plane_x_axis: x_axis,
                entities: vec![],
                constraints: vec![],
                projected: vec![],
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "FinishSketch", response)
    }

    /// Create a polygon sketch from explicit vertex positions in one call.
    pub fn polygon_sketch(
        &mut self,
        name: &str,
        origin: [f64; 3],
        normal: [f64; 3],
        vertices: &[(f64, f64)],
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;

        let plane = datum_plane_ref(Uuid::new_v4());
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::BeginSketch { plane },
            self.kernel.as_mut(),
        );

        let (entities, positions, profiles) = polygon_profile(vertices);
        for entity in entities {
            wasm_bridge::dispatch(
                &mut self.state,
                UiToEngine::AddSketchEntity { entity },
                self.kernel.as_mut(),
            );
        }

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::FinishSketch {
                provenance: None,
                solved_positions: positions,
                solved_profiles: profiles,
                plane_origin: origin,
                plane_normal: normal,
                plane_x_axis: None,
                entities: vec![],
                constraints: vec![],
                projected: vec![],
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "FinishSketch(polygon)", response)
    }

    /// Create a circular sketch (polygon approximation) in one call.
    pub fn circle_sketch(
        &mut self,
        name: &str,
        origin: [f64; 3],
        normal: [f64; 3],
        cx: f64,
        cy: f64,
        r: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;

        let plane = datum_plane_ref(Uuid::new_v4());
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::BeginSketch { plane },
            self.kernel.as_mut(),
        );

        let (entities, positions, profiles) = circle_profile(cx, cy, r, 16);
        for entity in entities {
            wasm_bridge::dispatch(
                &mut self.state,
                UiToEngine::AddSketchEntity { entity },
                self.kernel.as_mut(),
            );
        }

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::FinishSketch {
                provenance: None,
                solved_positions: positions,
                solved_profiles: profiles,
                plane_origin: origin,
                plane_normal: normal,
                plane_x_axis: None,
                entities: vec![],
                constraints: vec![],
                projected: vec![],
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "FinishSketch(circle)", response)
    }

    /// Create a true NURBS circle sketch (matching GUI path) in one call.
    ///
    /// Unlike `circle_sketch` which creates a polygon approximation, this creates
    /// a true circular wire via rsweep (rational B-spline), matching the exact
    /// code path used when a user draws a circle in the GUI.
    pub fn true_circle_sketch(
        &mut self,
        name: &str,
        origin: [f64; 3],
        normal: [f64; 3],
        cx: f64,
        cy: f64,
        r: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;

        let plane = datum_plane_ref(Uuid::new_v4());
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::BeginSketch { plane },
            self.kernel.as_mut(),
        );

        // Create a single Circle entity (the GUI creates this when user draws a circle)
        let circle_entity = SketchEntity::Circle {
            id: 1,
            center_id: 2,
            radius: r,
            construction: false,
        };
        let center_entity = SketchEntity::Point {
            id: 2,
            x: cx,
            y: cy,
            construction: true,
        };

        for entity in [center_entity, circle_entity] {
            wasm_bridge::dispatch(
                &mut self.state,
                UiToEngine::AddSketchEntity { entity },
                self.kernel.as_mut(),
            );
        }

        // Create profile with CircleProfile (matching GUI's finishSketch enhancement)
        let mut positions = std::collections::HashMap::new();
        positions.insert(2, (cx, cy));

        let profiles = vec![ClosedProfile {
            entity_ids: vec![1],
            is_outer: true,
            vertex_ids: vec![],
            circle: Some(waffle_types::CircleProfile {
                center_u: cx,
                center_v: cy,
                radius: r,
            }),
            spline_segments: vec![],
            arc_segments: vec![],
        }];

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::FinishSketch {
                provenance: None,
                solved_positions: positions,
                solved_profiles: profiles,
                plane_origin: origin,
                plane_normal: normal,
                plane_x_axis: None,
                entities: vec![],
                constraints: vec![],
                projected: vec![],
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "FinishSketch(true_circle)", response)
    }

    // ── Manual Sketch ───────────────────────────────────────────────────

    /// Begin a manual sketch on the given plane.
    pub fn begin_sketch(&mut self, origin: [f64; 3], normal: [f64; 3]) -> &mut Self {
        let plane = datum_plane_ref(Uuid::new_v4());
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::BeginSketch { plane },
            self.kernel.as_mut(),
        );
        // Store plane info for finish_sketch_manual
        self.history
            .push(("BeginSketch".into(), format!("{:?}/{:?}", origin, normal)));
        self
    }

    /// Add a point entity to the active sketch.
    pub fn add_point(&mut self, id: u32, x: f64, y: f64) -> &mut Self {
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddSketchEntity {
                entity: SketchEntity::Point {
                    id,
                    x,
                    y,
                    construction: false,
                },
            },
            self.kernel.as_mut(),
        );
        self
    }

    /// Add a line entity to the active sketch.
    pub fn add_line(&mut self, id: u32, start: u32, end: u32) -> &mut Self {
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddSketchEntity {
                entity: SketchEntity::Line {
                    id,
                    start_id: start,
                    end_id: end,
                    construction: false,
                },
            },
            self.kernel.as_mut(),
        );
        self
    }

    /// Add a circle entity to the active sketch.
    pub fn add_circle_entity(&mut self, id: u32, center: u32, radius: f64) -> &mut Self {
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddSketchEntity {
                entity: SketchEntity::Circle {
                    id,
                    center_id: center,
                    radius,
                    construction: false,
                },
            },
            self.kernel.as_mut(),
        );
        self
    }

    /// Add an arc entity to the active sketch.
    pub fn add_arc(&mut self, id: u32, center: u32, start: u32, end: u32) -> &mut Self {
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddSketchEntity {
                entity: SketchEntity::Arc {
                    id,
                    center_id: center,
                    start_id: start,
                    end_id: end,
                    construction: false,
                },
            },
            self.kernel.as_mut(),
        );
        self
    }

    /// Add one entity to the sketch begun with [`begin_sketch`](Self::begin_sketch).
    /// The finished sketch then carries its entities (as the app's does), which
    /// the rebuild needs for anything derived from them — region identity
    /// re-resolution, projection, gears.
    pub fn add_sketch_entity(&mut self, entity: waffle_types::SketchEntity) -> &mut Self {
        wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddSketchEntity { entity },
            self.kernel.as_mut(),
        );
        self
    }

    /// Finish the manual sketch with explicit positions and profiles.
    pub fn finish_sketch_manual(
        &mut self,
        name: &str,
        positions: HashMap<u32, (f64, f64)>,
        profiles: Vec<ClosedProfile>,
        origin: [f64; 3],
        normal: [f64; 3],
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::FinishSketch {
                provenance: None,
                solved_positions: positions,
                solved_profiles: profiles,
                plane_origin: origin,
                plane_normal: normal,
                plane_x_axis: None,
                entities: vec![],
                constraints: vec![],
                projected: vec![],
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "FinishSketch(manual)", response)
    }

    // ── Feature Operations ──────────────────────────────────────────────

    /// Add an extrude feature.
    pub fn extrude(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: None,
                        symmetric: false,
                        cut: false,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Extrude)", response)
    }

    /// Add a standalone (non-merging) extrude feature for explicit boolean operations.
    pub fn extrude_no_merge(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: None,
                        symmetric: false,
                        cut: false,
                        merge: false,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Extrude)", response)
    }

    /// Add an arbitrary operation as a named feature (for operation kinds
    /// without a dedicated shortcut — patterns, mate connectors, …).
    pub fn add_operation(
        &mut self,
        name: &str,
        operation: Operation,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let label = format!("AddFeature({})", operation.type_tag());
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation,
            },
            self.kernel.as_mut(),
        );
        self.extract_last_feature_id(name, &label, response)
    }

    /// Edit an existing extrude feature's depth and rebuild (KV13 F4
    /// edit-survival testing). Drives `Engine::edit_feature` directly.
    pub fn edit_extrude_depth(&mut self, name: &str, depth: f64) -> Result<(), HarnessError> {
        let id = self.feature_id(name)?;
        let mut op = self
            .state
            .engine
            .tree
            .find_feature(id)
            .ok_or_else(|| HarnessError::Engine(format!("no feature {name}")))?
            .operation
            .clone();
        if let Operation::Extrude { params } = &mut op {
            params.depth = depth;
        } else {
            return Err(HarnessError::Engine(format!("{name} is not an extrude")));
        }
        self.state
            .engine
            .edit_feature(id, op, self.kernel.as_mut())
            .map_err(|e| HarnessError::Engine(e.to_string()))
    }

    /// Add a cut extrude feature.
    pub fn extrude_cut(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: None,
                        symmetric: false,
                        cut: true,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeCut)", response)
    }

    /// Add an extrude feature with explicit direction (for sketch-on-face).
    pub fn extrude_on_face(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
        direction: [f64; 3],
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: Some(direction),
                        symmetric: false,
                        cut: false,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeOnFace)", response)
    }

    /// Add an extrude feature with full control over all parameters.
    pub fn extrude_advanced(
        &mut self,
        name: &str,
        sketch_name: &str,
        params: ExtrudeParams,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        // Override sketch_id from the named sketch
        let sketch_id = self.feature_id(sketch_name)?;
        let mut p = params;
        p.sketch_id = sketch_id;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude { params: p },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeAdvanced)", response)
    }

    /// Add an extrude feature with ThroughAll depth mode.
    pub fn extrude_through_all(
        &mut self,
        name: &str,
        sketch_name: &str,
        cut: bool,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth: 1.0, // fallback for ThroughAll
                        direction: None,
                        symmetric: false,
                        cut,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::ThroughAll,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeThroughAll)", response)
    }

    /// Add an extrude feature up to a reference (face, vertex, or datum plane).
    pub fn extrude_up_to(
        &mut self,
        name: &str,
        sketch_name: &str,
        reference: waffle_types::GeomRef,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth: 1.0, // fallback
                        direction: None,
                        symmetric: false,
                        cut: false,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::UpTo { reference },
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeUpTo)", response)
    }

    /// Add an extrude feature with an explicit direction vector.
    pub fn extrude_directed(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
        direction: [f64; 3],
        cut: bool,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: Some(direction),
                        symmetric: false,
                        cut,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeDirected)", response)
    }

    /// Add a standalone directed extrude (no auto-merge) for explicit boolean operations.
    pub fn extrude_directed_no_merge(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
        direction: [f64; 3],
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: Some(direction),
                        symmetric: false,
                        cut: false,
                        merge: false,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: None,
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeDirectedNoMerge)", response)
    }

    /// Add a bidirectional extrude with independent depths in each direction.
    pub fn extrude_bidirectional(
        &mut self,
        name: &str,
        sketch_name: &str,
        depth: f64,
        second_depth: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth,
                        direction: None,
                        symmetric: false,
                        cut: false,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: Some(SecondDirection::Blind {
                            depth: second_depth,
                            depth_expr: None,
                        }),
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeBidirectional)", response)
    }

    /// Add a symmetric extrude (equal depth in both directions).
    pub fn extrude_symmetric(
        &mut self,
        name: &str,
        sketch_name: &str,
        total_depth: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Extrude {
                    params: ExtrudeParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        depth: total_depth / 2.0,
                        direction: None,
                        symmetric: false,
                        cut: false,
                        merge: true,
                        target_body: None,
                        depth_mode: DepthMode::Blind,
                        second_direction: Some(SecondDirection::Symmetric),
                        region: None,
                        regions: Vec::new(),
                        depth_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(ExtrudeSymmetric)", response)
    }

    /// Add a revolve feature.
    pub fn revolve(
        &mut self,
        name: &str,
        sketch_name: &str,
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        angle_deg: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Revolve {
                    params: RevolveParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        axis_origin,
                        axis_direction: axis_dir,
                        angle: angle_deg,
                        cut: false,
                        merge: false,
                        angle_expr: None,
                        axis_origin_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Revolve)", response)
    }

    /// [`Self::revolve`] as a CUT that merges into the existing body (the
    /// corpus generator's `revolve(…, cut)` op: `cut: true, merge: true`).
    pub fn revolve_cut(
        &mut self,
        name: &str,
        sketch_name: &str,
        axis_origin: [f64; 3],
        axis_dir: [f64; 3],
        angle_deg: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Revolve {
                    params: RevolveParams {
                        combine: None,
                        targets: None,
                        sketch_id,
                        profile_index: 0,
                        profile_entity_ids: None,
                        axis_origin,
                        axis_direction: axis_dir,
                        angle: angle_deg,
                        cut: true,
                        merge: true,
                        angle_expr: None,
                        axis_origin_expr: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Revolve cut)", response)
    }

    /// Add a pipe sweep along the sketch entities `entity_ids` of
    /// `sketch_name` (`specs/b2_pipe_sweep.md`): `radius` / `inner_radius`
    /// in meters, `NewBody`.
    pub fn pipe(
        &mut self,
        name: &str,
        sketch_name: &str,
        entity_ids: &[u32],
        radius: f64,
        inner_radius: Option<f64>,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Pipe {
                    params: PipeParams {
                        sketch_id,
                        entity_ids: entity_ids.to_vec(),
                        radius,
                        radius_expr: None,
                        inner_radius,
                        inner_radius_expr: None,
                        combine: None,
                        targets: None,
                    },
                },
            },
            self.kernel.as_mut(),
        );
        self.extract_last_feature_id(name, "AddFeature(Pipe)", response)
    }

    /// Add an `Operation::BoardShape` feature referencing a named upstream sketch.
    pub fn board_shape(
        &mut self,
        name: &str,
        sketch_name: &str,
        board: &str,
        thickness: f64,
        roles: std::collections::BTreeMap<u32, feature_engine::types::BoardEntityRole>,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let sketch_id = self.feature_id(sketch_name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::BoardShape {
                    params: feature_engine::types::BoardShapeParams {
                        sketch_id,
                        board: board.to_string(),
                        thickness,
                        thickness_expr: None,
                        roles,
                    },
                },
            },
            self.kernel.as_mut(),
        );
        self.extract_last_feature_id(name, "AddFeature(BoardShape)", response)
    }

    /// Add a fillet feature targeting edges of another feature.
    pub fn fillet(&mut self, name: &str, target: &str, radius: f64) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let target_id = self.feature_id(target)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Fillet {
                    params: FilletParams {
                        edges: vec![edge_ref_best_effort(target_id)],
                        radius,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Fillet)", response)
    }

    /// Add a chamfer feature targeting edges of another feature.
    pub fn chamfer(
        &mut self,
        name: &str,
        target: &str,
        distance: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let target_id = self.feature_id(target)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Chamfer {
                    params: ChamferParams {
                        edges: vec![edge_ref_best_effort(target_id)],
                        distance,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Chamfer)", response)
    }

    /// Add a shell feature removing faces of another feature.
    pub fn shell(
        &mut self,
        name: &str,
        target: &str,
        thickness: f64,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let target_id = self.feature_id(target)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::Shell {
                    params: ShellParams {
                        faces_to_remove: vec![face_ref(target_id, Role::EndCapPositive, 0)],
                        thickness,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        self.extract_last_feature_id(name, "AddFeature(Shell)", response)
    }

    /// Add a boolean union feature.
    pub fn boolean_union(&mut self, name: &str, a: &str, b: &str) -> Result<Uuid, HarnessError> {
        self.boolean_op(name, a, b, BooleanOp::Union)
    }

    /// Add a boolean subtract feature (a minus b).
    pub fn boolean_subtract(&mut self, name: &str, a: &str, b: &str) -> Result<Uuid, HarnessError> {
        self.boolean_op(name, a, b, BooleanOp::Subtract)
    }

    /// Add a boolean intersect feature.
    pub fn boolean_intersect(
        &mut self,
        name: &str,
        a: &str,
        b: &str,
    ) -> Result<Uuid, HarnessError> {
        self.boolean_op(name, a, b, BooleanOp::Intersect)
    }

    fn boolean_op(
        &mut self,
        name: &str,
        a: &str,
        b: &str,
        op: BooleanOp,
    ) -> Result<Uuid, HarnessError> {
        self.check_name_available(name)?;
        let a_id = self.feature_id(a)?;
        let b_id = self.feature_id(b)?;

        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::AddFeature {
                provenance: None,
                operation: Operation::BooleanCombine {
                    params: BooleanParams {
                        body_a: body_ref(a_id),
                        body_b: body_ref(b_id),
                        operation: op,
                    },
                },
            },
            self.kernel.as_mut(),
        );

        let id = self.extract_last_feature_id(name, "AddFeature(Boolean)", response)?;

        // Check if the boolean failed during rebuild (error stored in engine.errors)
        for (err_id, err_msg) in &self.state.engine.errors {
            if *err_id == id {
                return Err(HarnessError::Engine(err_msg.clone()));
            }
        }
        Ok(id)
    }

    // ── History ─────────────────────────────────────────────────────────

    /// Undo the last operation.
    pub fn undo(&mut self) -> Result<&mut Self, HarnessError> {
        let response =
            wasm_bridge::dispatch(&mut self.state, UiToEngine::Undo, self.kernel.as_mut());
        match response {
            EngineToUi::ModelUpdated { .. } => {
                self.history.push(("Undo".into(), "ModelUpdated".into()));
                Ok(self)
            }
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected undo response".into(),
            }),
        }
    }

    /// Redo the last undone operation.
    pub fn redo(&mut self) -> Result<&mut Self, HarnessError> {
        let response =
            wasm_bridge::dispatch(&mut self.state, UiToEngine::Redo, self.kernel.as_mut());
        match response {
            EngineToUi::ModelUpdated { .. } => {
                self.history.push(("Redo".into(), "ModelUpdated".into()));
                Ok(self)
            }
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected redo response".into(),
            }),
        }
    }

    // ── Feature Management ──────────────────────────────────────────────

    /// Suppress a feature by name.
    pub fn suppress(&mut self, name: &str) -> Result<&mut Self, HarnessError> {
        let id = self.feature_id(name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::SuppressFeature {
                feature_id: id,
                suppressed: true,
            },
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::ModelUpdated { .. } => Ok(self),
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected suppress response".into(),
            }),
        }
    }

    /// Unsuppress a feature by name.
    pub fn unsuppress(&mut self, name: &str) -> Result<&mut Self, HarnessError> {
        let id = self.feature_id(name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::SuppressFeature {
                feature_id: id,
                suppressed: false,
            },
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::ModelUpdated { .. } => Ok(self),
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected unsuppress response".into(),
            }),
        }
    }

    /// Delete a feature by name.
    pub fn delete_feature(&mut self, name: &str) -> Result<&mut Self, HarnessError> {
        let id = self.feature_id(name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::DeleteFeature { feature_id: id },
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::ModelUpdated { .. } => {
                self.named_features.remove(name);
                Ok(self)
            }
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected delete response".into(),
            }),
        }
    }

    /// Reorder a feature by name to a new position.
    pub fn reorder(&mut self, name: &str, position: usize) -> Result<&mut Self, HarnessError> {
        let id = self.feature_id(name)?;
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::ReorderFeature {
                feature_id: id,
                new_position: position,
            },
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::ModelUpdated { .. } => Ok(self),
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected reorder response".into(),
            }),
        }
    }

    // ── Queries ─────────────────────────────────────────────────────────

    /// Get the UUID of a named feature.
    pub fn feature_id(&self, name: &str) -> Result<Uuid, HarnessError> {
        self.named_features
            .get(name)
            .copied()
            .ok_or_else(|| HarnessError::FeatureNotFound {
                name: name.to_string(),
            })
    }

    /// Get the current feature count.
    pub fn feature_count(&self) -> usize {
        self.state.engine.tree.features.len()
    }

    /// Get the solid handle for a named feature.
    pub fn solid_handle(&self, name: &str) -> Result<KernelSolidHandle, HarnessError> {
        let id = self.feature_id(name)?;
        let result = self
            .state
            .engine
            .get_result(id)
            .ok_or_else(|| HarnessError::NoSolid {
                name: name.to_string(),
            })?;
        if result.outputs.is_empty() {
            return Err(HarnessError::NoSolid {
                name: name.to_string(),
            });
        }
        Ok(result.outputs[0].1.handle.clone())
    }

    /// Tessellate a named feature's solid (first/main output only).
    pub fn tessellate(&mut self, name: &str) -> Result<RenderMesh, HarnessError> {
        let handle = self.solid_handle(name)?;
        self.kernel
            .tessellate(&handle, 0.1)
            .map_err(|e| HarnessError::Engine(e.to_string()))
    }

    /// Tessellate with explicit tolerance (e.g., 0.0001 to match WASM path).
    pub fn tessellate_with_tol(
        &mut self,
        name: &str,
        tol: f64,
    ) -> Result<RenderMesh, HarnessError> {
        let handle = self.solid_handle(name)?;
        self.kernel
            .tessellate(&handle, tol)
            .map_err(|e| HarnessError::Engine(e.to_string()))
    }

    /// Tessellate all outputs of a named feature (for multi-body results).
    pub fn tessellate_all(&mut self, name: &str) -> Result<Vec<RenderMesh>, HarnessError> {
        let id = self.feature_id(name)?;
        let result = self
            .state
            .engine
            .get_result(id)
            .ok_or_else(|| HarnessError::NoSolid {
                name: name.to_string(),
            })?;
        let handles: Vec<_> = result
            .outputs
            .iter()
            .map(|(_, b)| b.handle.clone())
            .collect();
        let mut meshes = Vec::with_capacity(handles.len());
        for handle in handles {
            let mesh = self
                .kernel
                .tessellate(&handle, 0.1)
                .map_err(|e| HarnessError::Engine(e.to_string()))?;
            meshes.push(mesh);
        }
        Ok(meshes)
    }

    /// Every output body handle of a named feature, in output order — a
    /// multi-body result (a cut that splits its target into disjoint shells)
    /// has more than one, and [`Self::solid_handle`] returns only the first.
    pub fn solid_handles(&self, name: &str) -> Result<Vec<KernelSolidHandle>, HarnessError> {
        let id = self.feature_id(name)?;
        let result = self
            .state
            .engine
            .get_result(id)
            .ok_or_else(|| HarnessError::NoSolid {
                name: name.to_string(),
            })?;
        Ok(result
            .outputs
            .iter()
            .map(|(_, b)| b.handle.clone())
            .collect())
    }

    /// Tessellate a feature and merge ALL its bodies into one `RenderMesh`
    /// (concatenating vertices/normals/indices, offsetting indices and face
    /// ranges). For multi-body results (e.g. a disjoint union), this gives the
    /// aggregate geometry — volume sums and the bbox is the union of bodies.
    pub fn tessellate_combined(&mut self, name: &str) -> Result<RenderMesh, HarnessError> {
        Ok(merge_meshes(self.tessellate_all(name)?))
    }

    /// Get topology counts (V, E, F) for a named feature's solid.
    pub fn topology_counts(&self, name: &str) -> Result<(usize, usize, usize), HarnessError> {
        let handle = self.solid_handle(name)?;
        let introspect = self.kernel.as_introspect();
        let v = introspect.list_vertices(&handle).len();
        let e = introspect.list_edges(&handle).len();
        let f = introspect.list_faces(&handle).len();
        Ok((v, e, f))
    }

    /// Get face signatures for a named feature's solid.
    pub fn face_signatures(
        &self,
        name: &str,
    ) -> Result<Vec<(waffle_types::kernel::KernelId, TopoSignature)>, HarnessError> {
        let handle = self.solid_handle(name)?;
        let introspect = self.kernel.as_introspect();
        Ok(introspect.compute_all_signatures(&handle, TopoKind::Face))
    }

    /// Build a GeomRef to select a face by role on a named feature.
    pub fn select_face_by_role(
        &self,
        name: &str,
        role: Role,
        idx: usize,
    ) -> Result<GeomRef, HarnessError> {
        let id = self.feature_id(name)?;
        Ok(face_ref(id, role, idx))
    }

    /// Select a face by approximate normal direction.
    pub fn select_face_by_normal(
        &self,
        name: &str,
        normal: [f64; 3],
        tol: f64,
    ) -> Result<GeomRef, HarnessError> {
        let id = self.feature_id(name)?;
        Ok(GeomRef {
            kind: TopoKind::Face,
            anchor: Anchor::FeatureOutput {
                feature_id: id,
                output_key: OutputKey::Main,
            },
            selector: Selector::Query {
                query: TopoQuery {
                    filters: vec![Filter::NormalDirection {
                        direction: normal,
                        tolerance: tol,
                    }],
                    tie_break: Some(TieBreak::LargestArea),
                },
            },
            policy: ResolvePolicy::BestEffort,
            scope: None,
        })
    }

    /// Get a reference to the kernel bundle (for direct oracle calls).
    pub fn kernel_ref(&self) -> &dyn KernelBundle {
        self.kernel.as_ref()
    }

    /// Get a mutable reference to the kernel bundle.
    pub fn kernel_mut(&mut self) -> &mut dyn KernelBundle {
        self.kernel.as_mut()
    }

    /// Dispatch a `UiToEngine` message against this builder's state and kernel.
    pub fn dispatch(&mut self, msg: UiToEngine) -> EngineToUi {
        wasm_bridge::dispatch(&mut self.state, msg, self.kernel.as_mut())
    }

    /// Force a full engine rebuild from scratch against this builder's kernel.
    pub fn rebuild_from_scratch(&mut self) {
        self.state.engine.rebuild_from_scratch(self.kernel.as_mut());
    }

    /// Call an AGENT TOOL against this model — the same `execute_tool` entry
    /// the MCP relay reaches, with this builder's state and kernel.
    ///
    /// It exists because `&mut self.state` and `self.kernel_mut()` cannot both
    /// be borrowed from outside; the split happens here. The S4 corpus drives
    /// the tools with a `MockKernel`, which answers about the solver but not
    /// about the solid — so a tool-level defect that only shows up in geometry
    /// (an extrude that stops matching its profile after a sketch edit) needs
    /// the real kernel on the other side of the door.
    pub fn agent_tool(
        &mut self,
        name: &str,
        args: serde_json::Value,
    ) -> wasm_bridge::tools::ToolResult {
        let context = serde_json::json!({ "agent_name": "test-harness" });
        wasm_bridge::execute_tool(
            &mut self.state,
            self.kernel.as_mut(),
            name,
            &args,
            Some(&context),
        )
    }

    /// Give a builder name to a feature this builder did not create — the
    /// companion to [`Self::agent_tool`], whose features arrive as a uuid in a
    /// tool's answer rather than as the last feature of a dispatch.
    pub fn name_feature_by_id(&mut self, name: &str, feature_id: &str) {
        let id: Uuid = feature_id.parse().expect("a feature uuid");
        self.named_features.insert(name.to_string(), id);
    }

    /// Get engine errors.
    pub fn engine_errors(&self) -> &[(Uuid, String)] {
        &self.state.engine.errors
    }

    /// Get engine warnings.
    pub fn engine_warnings(&self) -> &[String] {
        &self.state.engine.warnings
    }

    /// Get feature IDs consumed by successful boolean operations.
    pub fn consumed_features(&self) -> &std::collections::HashSet<Uuid> {
        &self.state.engine.consumed_features
    }

    /// Get the OpResult for a named feature (if it has one).
    pub fn op_result(&self, name: &str) -> Result<&OpResult, HarnessError> {
        let id = self.feature_id(name)?;
        self.state
            .engine
            .get_result(id)
            .ok_or_else(|| HarnessError::NoSolid {
                name: name.to_string(),
            })
    }

    /// Count distinct (unconsumed) solid outputs — for merge validation.
    ///
    /// Counts non-suppressed, non-sketch, non-datum features that produced
    /// `OutputKey::Main` outputs and were not consumed by boolean operations.
    pub fn distinct_solid_count(&self) -> usize {
        let tree = &self.state.engine.tree;
        let limit = tree.active_index.unwrap_or(tree.features.len());
        let mut count = 0;
        for feature in &tree.features[..limit] {
            if feature.suppressed {
                continue;
            }
            if matches!(
                &feature.operation,
                Operation::Sketch { .. } | Operation::DatumPlane { .. }
            ) {
                continue;
            }
            if self.state.engine.consumed_features.contains(&feature.id) {
                continue;
            }
            if let Some(result) = self.state.engine.get_result(feature.id) {
                if result.outputs.iter().any(|(k, _)| *k == OutputKey::Main) {
                    count += 1;
                }
            }
        }
        count
    }

    /// Every LIVE body's kernel handle (the same walk as
    /// [`Self::distinct_solid_count`]: unsuppressed, unconsumed, solid-bearing
    /// features), one per output body, in feature order.
    ///
    /// This is what an oracle that is not about meshes needs — the projection
    /// sweep asks the kernel for curves, not triangles — so the walk lives
    /// here once instead of being copied per oracle.
    pub fn live_solid_handles(&self) -> Vec<KernelSolidHandle> {
        let tree = &self.state.engine.tree;
        let limit = tree.active_index.unwrap_or(tree.features.len());
        let mut handles = Vec::new();
        for feature in &tree.features[..limit] {
            if feature.suppressed {
                continue;
            }
            if matches!(
                &feature.operation,
                Operation::Sketch { .. } | Operation::DatumPlane { .. }
            ) {
                continue;
            }
            if self.state.engine.consumed_features.contains(&feature.id) {
                continue;
            }
            if let Some(result) = self.state.engine.get_result(feature.id) {
                handles.extend(result.outputs.iter().map(|(_, b)| b.handle.clone()));
            }
        }
        handles
    }

    /// Tessellate every LIVE body in the model ([`Self::live_solid_handles`]),
    /// one mesh per output body. Deliberate multi-body cases sum volumes over
    /// this set — `tessellate_last_with_tol` only covers the LAST feature's
    /// bodies.
    pub fn tessellate_live_with_tol(&mut self, tol: f64) -> Result<Vec<RenderMesh>, HarnessError> {
        let handles = self.live_solid_handles();
        let mut meshes = Vec::with_capacity(handles.len());
        for handle in handles {
            meshes.push(
                self.kernel
                    .tessellate(&handle, tol)
                    .map_err(|e| HarnessError::Engine(e.to_string()))?,
            );
        }
        Ok(meshes)
    }

    /// Get the dispatch history log.
    pub fn history(&self) -> &[(String, String)] {
        &self.history
    }

    // ── File I/O ────────────────────────────────────────────────────────

    /// Save the project and return the JSON string.
    pub fn save(&mut self) -> Result<String, HarnessError> {
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::SaveProject,
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::SaveReady { json_data } => Ok(json_data),
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected save response".into(),
            }),
        }
    }

    /// Load a project from JSON, replacing the current state.
    pub fn load(&mut self, json: &str) -> Result<&mut Self, HarnessError> {
        let response = wasm_bridge::dispatch(
            &mut self.state,
            UiToEngine::LoadProject {
                data: json.to_string(),
            },
            self.kernel.as_mut(),
        );
        match response {
            EngineToUi::ModelUpdated { .. } => {
                // Re-map named features from the loaded tree
                self.named_features.clear();
                for feature in &self.state.engine.tree.features {
                    self.named_features.insert(feature.name.clone(), feature.id);
                }
                Ok(self)
            }
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: "unexpected load response".into(),
            }),
        }
    }

    /// Tessellate the last non-suppressed feature that has a solid output.
    ///
    /// Useful after `load()` when feature names aren't known in advance.
    pub fn tessellate_last(&mut self) -> Result<RenderMesh, HarnessError> {
        self.tessellate_last_with_tol(0.1)
    }

    /// Tessellate the last non-suppressed feature with explicit tolerance.
    ///
    /// Use this for scale-adaptive tessellation (e.g., `scale * 0.01`).
    pub fn tessellate_last_with_tol(&mut self, tol: f64) -> Result<RenderMesh, HarnessError> {
        Ok(merge_meshes(self.tessellate_last_bodies_with_tol(tol)?))
    }

    /// The output bodies of the last active solid-bearing feature — the
    /// bodies [`Self::tessellate_last_bodies_with_tol`] tessellates. A feature
    /// can carry several disjoint bodies (a disjoint union, a cut that falls
    /// apart).
    pub fn last_body_handles(&self) -> Vec<KernelSolidHandle> {
        let tree = &self.state.engine.tree;
        let limit = tree.active_index.unwrap_or(tree.features.len());
        for feature in tree.features[..limit].iter().rev() {
            if feature.suppressed {
                continue;
            }
            if let Some(result) = self.state.engine.get_result(feature.id) {
                if !result.outputs.is_empty() {
                    return result
                        .outputs
                        .iter()
                        .map(|(_, b)| b.handle.clone())
                        .collect();
                }
            }
        }
        Vec::new()
    }

    /// [`Self::tessellate_last_with_tol`] WITHOUT the merge: one `RenderMesh`
    /// per output body of the last solid-bearing feature, in output order.
    ///
    /// A per-SOLID oracle (`check_no_self_intersection`, whose question is
    /// whether one solid penetrates itself) must judge these, not the merge —
    /// on the merge, two separate live bodies that legitimately overlap read
    /// as one solid penetrating itself (P0010, 2026-10-03).
    pub fn tessellate_last_bodies_with_tol(
        &mut self,
        tol: f64,
    ) -> Result<Vec<RenderMesh>, HarnessError> {
        let handles = self.last_body_handles();
        if handles.is_empty() {
            return Err(HarnessError::NoSolid {
                name: "no active features with solids".into(),
            });
        }
        let mut parts = Vec::with_capacity(handles.len());
        for handle in handles {
            parts.push(
                self.kernel
                    .tessellate(&handle, tol)
                    .map_err(|e| HarnessError::Engine(e.to_string()))?,
            );
        }
        Ok(parts)
    }

    /// Export a named feature's solid as binary STL.
    pub fn export_stl(&mut self, name: &str) -> Result<Vec<u8>, HarnessError> {
        let mesh = self.tessellate(name)?;
        stl::export_binary_stl(&mesh, name)
    }

    // ── Inline Assertions ───────────────────────────────────────────────

    /// Assert the feature tree has exactly `expected` features.
    pub fn assert_feature_count(&self, expected: usize) -> Result<&Self, HarnessError> {
        let actual = self.feature_count();
        if actual == expected {
            Ok(self)
        } else {
            Err(HarnessError::AssertionFailed {
                detail: format!(
                    "expected {} features, got {}. Features: {:?}",
                    expected,
                    actual,
                    self.state
                        .engine
                        .tree
                        .features
                        .iter()
                        .map(|f| &f.name)
                        .collect::<Vec<_>>()
                ),
            })
        }
    }

    /// Assert that a named feature has a solid (non-empty OpResult outputs).
    pub fn assert_has_solid(&self, name: &str) -> Result<&Self, HarnessError> {
        let id = self.feature_id(name)?;
        let result = self.state.engine.get_result(id);
        match result {
            Some(r) if !r.outputs.is_empty() => Ok(self),
            _ => Err(HarnessError::NoSolid {
                name: name.to_string(),
            }),
        }
    }

    /// Assert no engine errors exist.
    pub fn assert_no_errors(&self) -> Result<&Self, HarnessError> {
        if self.state.engine.errors.is_empty() {
            Ok(self)
        } else {
            Err(HarnessError::AssertionFailed {
                detail: format!(
                    "expected no errors, got {}: {:?}",
                    self.state.engine.errors.len(),
                    self.state.engine.errors
                ),
            })
        }
    }

    /// Assert that engine errors exist (useful for negative testing).
    pub fn assert_has_errors(&self) -> Result<&Self, HarnessError> {
        if !self.state.engine.errors.is_empty() {
            Ok(self)
        } else {
            Err(HarnessError::AssertionFailed {
                detail: "expected errors, but none found".to_string(),
            })
        }
    }

    // ── Oracle Integration ──────────────────────────────────────────────

    /// Run all mesh oracles on a named feature's tessellation.
    pub fn check_mesh(&mut self, name: &str) -> Result<Vec<oracle::OracleVerdict>, HarnessError> {
        let mesh = self.tessellate(name)?;
        Ok(oracle::run_all_mesh_checks(&mesh))
    }

    /// Run topology oracles on a named feature's solid.
    pub fn check_topology(&self, name: &str) -> Result<Vec<oracle::OracleVerdict>, HarnessError> {
        let handle = self.solid_handle(name)?;
        let introspect = self.kernel.as_introspect();
        Ok(oracle::run_topology_checks(introspect, &handle))
    }

    // ── Internal Helpers ────────────────────────────────────────────────

    fn check_name_available(&self, name: &str) -> Result<(), HarnessError> {
        if self.named_features.contains_key(name) {
            Err(HarnessError::DuplicateName {
                name: name.to_string(),
            })
        } else {
            Ok(())
        }
    }

    fn extract_last_feature_id(
        &mut self,
        name: &str,
        msg_type: &str,
        response: EngineToUi,
    ) -> Result<Uuid, HarnessError> {
        match response {
            EngineToUi::ModelUpdated { feature_tree, .. } => {
                let id = feature_tree
                    .features
                    .last()
                    .ok_or_else(|| HarnessError::DispatchError {
                        message: format!("{}: ModelUpdated but no features", msg_type),
                    })?
                    .id;
                self.named_features.insert(name.to_string(), id);
                self.history
                    .push((msg_type.to_string(), "ModelUpdated".to_string()));
                if self.auto_check {
                    self.check_errors()?;
                }
                Ok(id)
            }
            EngineToUi::Error { message, .. } => Err(HarnessError::DispatchError { message }),
            _ => Err(HarnessError::DispatchError {
                message: format!("{}: unexpected response", msg_type),
            }),
        }
    }

    fn check_errors(&self) -> Result<(), HarnessError> {
        if !self.state.engine.errors.is_empty() {
            let last = &self.state.engine.errors[self.state.engine.errors.len() - 1];
            Err(HarnessError::Engine(format!(
                "auto_check: engine error on feature {}: {}",
                last.0, last.1
            )))
        } else {
            Ok(())
        }
    }
}
