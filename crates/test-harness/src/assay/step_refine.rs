//! Kernel 1.0 gate 1.4 — the sampling error of the kernel's STEP export,
//! measured and removed (`docs/occt_parity_adjudication.md` §"Sampled
//! curves").
//!
//! `kernel_v2::step_export` writes every surface and every analytic curve
//! exactly. Its one procedural curve, the intersection of two quadrics or a
//! torus (`Curve::SurfacePair`), has no STEP entity, so the edge is written
//! as a polyline — a degree-1 `B_SPLINE_CURVE_WITH_KNOTS` through points
//! that each lie on both surfaces. The surfaces of the two faces the edge
//! bounds ARE the edge's definition; the polyline is a sampling of it.
//!
//! A reader that trims the two faces along the polyline reads a shape whose
//! faces differ from the kernel's by the slivers between each chord and the
//! curve: at the export's density a volume or an area read that way is 1e-6
//! to 1e-3 off, which is the whole of what the parity run's 1e-6 band sees
//! on such a row. This module rewrites the file so that it is not: each
//! sampled curve is replaced by a C¹ cubic B-spline through the same points
//! (and, at `density` > 1, through points inserted between them), with the
//! curve's own tangent at each point.
//!
//! Nothing here asks the kernel anything. The inputs are the file's own
//! entities: the polyline's points, and the two surfaces of the two
//! `ADVANCED_FACE`s that use the edge.
//!
//! - **An inserted point** is the point of S₁ ∩ S₂ in the plane normal to
//!   its chord, found by Newton iteration from the chord ([`project_pair`]).
//! - **The tangent** at a point is n₁ × n₂, the direction of S₁ ∩ S₂ there,
//!   oriented along the polyline.
//! - **The cubic** between consecutive points P, Q a distance c apart, with
//!   unit tangents t_P and t_Q, has Bézier points P, P + (c/3)·t_P,
//!   Q − (c/3)·t_Q, Q. Written as one B-spline with double interior knots at
//!   the cumulative chord lengths it is C¹, so a reader keeps it one edge.
//!   On an arc of curvature κ it strays κ³c⁴/128 from the curve where the
//!   chord strays κc²/8: fourth order in the chord against second.
//!
//! What is NOT repaired, so that a wrong export cannot be refined into a
//! right one: a point of a polyline that does not lie on both of its faces'
//! surfaces is left where it is, its curve is left a polyline, and the
//! distance is reported ([`RefineStats::max_residual`], `off_surface`). A
//! curve whose two faces share a surface, or whose Newton iteration does
//! not converge next to its chord, is likewise left alone and counted.
//!
//! [`RefineStats`] also carries the measured sampling error of the file as
//! written — the sagitta of every chord (the distance from the chord's
//! midpoint to the curve) and Σ sagitta × chord length, an area — and the
//! same two numbers for the cubics that replace them.
//!
//! What the refinement rests on, and where it stops being trusted: that the
//! point Newton reaches from a chord is a point of the arc that chord
//! samples, and that a cubic through two samples follows the arc between
//! them. Both hold for a chord that turns a little and neither is a
//! property of the export, which bounds a chord's sag and not its turn. So
//! the turn is measured — every chord's sagitta as a fraction of its length
//! ([`RefineStats::max_sagitta_over_chord`]) — and a curve with a chord
//! beyond [`MAX_SAGITTA_OVER_CHORD`], or whose polyline turns back on
//! itself, is counted ([`RefineStats::coarse`], `doubled_back`): a reading
//! of such a file is not one to accept an agreement from.
//!
//! The output is a function of the input text alone: entities are walked in
//! id order.
//!
//! [`file_census`] counts what one of the kernel's files holds — solids,
//! faces and distinct surfaces per type, and the faces that close around
//! their surface with no seam edge — by the same reading of the file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::occt_sidecar::FaceCensus;

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: V3) -> Option<V3> {
    let n = norm(a);
    (n > 0.0 && n.is_finite()).then(|| scale(a, 1.0 / n))
}

/// One of the five surfaces the kernel exports, in the file's frame and
/// unit (millimetres).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Surface {
    /// Through `origin`, normal `axis`.
    Plane {
        origin: V3,
        axis: V3,
    },
    Cylinder {
        origin: V3,
        axis: V3,
        radius: f64,
    },
    /// STEP's cone: radius `radius` in the plane through `origin`, growing
    /// by tan(`half_angle`) per unit along `axis`.
    Cone {
        origin: V3,
        axis: V3,
        radius: f64,
        half_angle: f64,
    },
    Sphere {
        origin: V3,
        radius: f64,
    },
    Torus {
        origin: V3,
        axis: V3,
        major: f64,
        minor: f64,
    },
}

impl Surface {
    /// Signed distance from `p` to the surface (a cone's is taken along the
    /// normal of the nearest generator; exact for the other four).
    pub fn signed_distance(&self, p: V3) -> f64 {
        match *self {
            Surface::Plane { origin, axis } => dot(sub(p, origin), axis),
            Surface::Cylinder {
                origin,
                axis,
                radius,
            } => radial(p, origin, axis).1 - radius,
            Surface::Cone {
                origin,
                axis,
                radius,
                half_angle,
            } => {
                let (h, r, _) = radial(p, origin, axis);
                (r - (radius + h * half_angle.tan())) * half_angle.cos()
            }
            Surface::Sphere { origin, radius } => norm(sub(p, origin)) - radius,
            Surface::Torus {
                origin,
                axis,
                major,
                minor,
            } => {
                let (h, r, _) = radial(p, origin, axis);
                (r - major).hypot(h) - minor
            }
        }
    }

    /// The unit normal of the surface's level set through `p`; `None` where
    /// it has none (on a cylinder's axis, at a sphere's centre, …).
    pub fn normal(&self, p: V3) -> Option<V3> {
        match *self {
            Surface::Plane { axis, .. } => Some(axis),
            Surface::Cylinder { origin, axis, .. } => radial(p, origin, axis).2,
            Surface::Cone {
                origin,
                axis,
                half_angle,
                ..
            } => {
                let er = radial(p, origin, axis).2?;
                unit(sub(
                    scale(er, half_angle.cos()),
                    scale(axis, half_angle.sin()),
                ))
            }
            Surface::Sphere { origin, .. } => unit(sub(p, origin)),
            Surface::Torus {
                origin,
                axis,
                major,
                ..
            } => {
                let (h, r, er) = radial(p, origin, axis);
                unit(add(scale(er?, r - major), scale(axis, h)))
            }
        }
    }
}

/// `p` about the axis through `origin`: its height along the axis, its
/// distance from it, and the unit radial direction (`None` on the axis).
fn radial(p: V3, origin: V3, axis: V3) -> (f64, f64, Option<V3>) {
    let d = sub(p, origin);
    let h = dot(d, axis);
    let rad = sub(d, scale(axis, h));
    let r = norm(rad);
    (h, r, unit(rad))
}

fn solve3(m: [V3; 3], rhs: V3) -> Option<V3> {
    let det = dot(m[0], cross(m[1], m[2]));
    let size = norm(m[0]) * norm(m[1]) * norm(m[2]);
    if !det.is_finite() || det.abs() <= 1e-14 * size {
        return None;
    }
    // Cramer's rule on the rows.
    let col = |k: usize| [m[0][k], m[1][k], m[2][k]];
    let (c0, c1, c2) = (col(0), col(1), col(2));
    Some([
        dot(rhs, cross(c1, c2)) / det,
        dot(c0, cross(rhs, c2)) / det,
        dot(c0, cross(c1, rhs)) / det,
    ])
}

/// The point of `s1` ∩ `s2` in the plane through `p` normal to the unit
/// vector `t`, by Newton iteration from `p`. `None` when the iteration does
/// not land on both surfaces (the surfaces are tangent there, or there is no
/// such point near `p`).
pub fn project_pair(s1: &Surface, s2: &Surface, p: V3, t: V3) -> Option<V3> {
    let mut q = p;
    for _ in 0..40 {
        let f = [
            s1.signed_distance(q),
            s2.signed_distance(q),
            dot(sub(q, p), t),
        ];
        let step = solve3([s1.normal(q)?, s2.normal(q)?, t], scale(f, -1.0))?;
        q = add(q, step);
        if norm(step) <= 1e-14 * (1.0 + norm(q)) {
            break;
        }
    }
    let on = on_surface_tolerance(q);
    (q.iter().all(|x| x.is_finite())
        && s1.signed_distance(q).abs() <= on
        && s2.signed_distance(q).abs() <= on)
        .then_some(q)
}

/// How far from a surface a point of a sampled curve may lie and still be
/// read as a point of it: 1e-9 of the point's own coordinates, and no less
/// than 1e-9 mm. The export projects each sample onto both surfaces to
/// about 1e-13 of its coordinates.
fn on_surface_tolerance(p: V3) -> f64 {
    1e-9 * (1.0 + norm(p))
}

/// The largest sagitta of a chord, as a fraction of the chord's length, at
/// which a refined curve is still read as the curve its polyline samples.
/// On a circle a chord that turns by θ has sagitta / chord = tan(θ/4) / 2;
/// 0.0262 is a turn of 12°.
///
/// SOURCE: measured, not derived. The export bounds the SAG of a chord
/// (`kernel_v2::tessellate`'s surface-pair sampler: the sag of a 2π/n_seg
/// step on the smallest local radius of the two SURFACES), not its turn, so
/// a curve that turns tighter than its surfaces do can be written with
/// chords that turn by any angle. The parity run of 2026-12-30 (kernel
/// commit 4d3ecdb7; 2,000 boolean steps; 54,970 chords of 39,723 sampled
/// curves in the 324 files it kept that carry one) has its largest ratio at
/// 0.02616. In that regime 4 and 8 cubic pieces per chord give every row
/// the same verdict, which is the evidence that the refined reading has
/// converged there. Beyond it nothing was measured, and the bound is that
/// measurement, not a margin over it: a curve with such a chord is refined
/// all the same and counted ([`RefineStats::coarse`]), and the parity run
/// takes no agreement from a file that has one. Raising the bound takes a
/// run that measures the same convergence on coarser chords.
pub const MAX_SAGITTA_OVER_CHORD: f64 = 0.0262;

/// What refining one file did, and the sampling error it measured. Lengths
/// are the file's (millimetres), areas mm².
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RefineStats {
    /// Sampled curves (degree-1 `B_SPLINE_CURVE_WITH_KNOTS`) in the file.
    pub curves: usize,
    /// Their chords, and total length.
    pub chords: usize,
    pub length: f64,
    /// Curves replaced by a cubic.
    pub refined: usize,
    /// Curves left as written because a point of theirs is not on both of
    /// their faces' surfaces. A finding about the export.
    pub off_surface: usize,
    /// Curves left as written for another reason: the edge does not bound
    /// exactly two faces, the two faces share a surface, or the iteration
    /// did not converge next to a chord.
    pub unrefined: usize,
    /// The largest distance of a sample point from either of its two
    /// surfaces.
    pub max_residual: f64,
    /// The largest chord sagitta — distance from a chord's midpoint to the
    /// curve — and Σ sagitta × chord length over the chords that have one.
    pub max_sagitta: f64,
    pub sagitta_area: f64,
    /// The largest sagitta of a chord as a fraction of that chord's length:
    /// how far a chord of the file turns (tan(θ/4)/2 on a circle).
    pub max_sagitta_over_chord: f64,
    /// Curves with a chord beyond [`MAX_SAGITTA_OVER_CHORD`]. They are
    /// refined where the iteration converges; the count says the file is
    /// outside the regime in which the refinement was measured.
    pub coarse: usize,
    /// Curves left as written because their polyline turns back on itself
    /// (two consecutive chords at more than a right angle): the samples are
    /// not in order along one arc.
    pub doubled_back: usize,
    /// The same for the cubics written in their place (their midpoints
    /// against the curve).
    pub max_sagitta_refined: f64,
    pub sagitta_area_refined: f64,
}

/// A rewritten file and what was measured on the way.
#[derive(Debug, Clone, PartialEq)]
pub struct Refined {
    pub text: String,
    pub stats: RefineStats,
}

// ── The file ────────────────────────────────────────────────────────────────

struct Entity<'a> {
    name: &'a str,
    args: Vec<&'a str>,
}

/// Split a parameter list at its top-level commas.
fn split_args(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut in_string) = (0i32, 0usize, false);
    for (i, ch) in s.char_indices() {
        match ch {
            '\'' => in_string = !in_string,
            '(' if !in_string => depth += 1,
            ')' if !in_string => depth -= 1,
            ',' if !in_string && depth == 0 => {
                out.push(s[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = s[start..].trim();
    if !last.is_empty() {
        out.push(last);
    }
    out
}

fn list(s: &str) -> Result<Vec<&str>, String> {
    let s = s.trim();
    s.strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .map(split_args)
        .ok_or_else(|| format!("expected a list, found `{s}`"))
}

fn reference(s: &str) -> Result<usize, String> {
    s.trim()
        .strip_prefix('#')
        .and_then(|n| n.parse().ok())
        .ok_or_else(|| format!("expected an entity reference, found `{s}`"))
}

fn real(s: &str) -> Result<f64, String> {
    s.trim()
        .parse()
        .map_err(|_| format!("expected a number, found `{s}`"))
}

/// A STEP real: 17 significant digits, always with a decimal point.
fn step_real(x: f64) -> String {
    format!("{x:.16E}")
}

struct File<'a> {
    /// By id, so that every walk over the file is in one order.
    entities: BTreeMap<usize, Entity<'a>>,
    /// The largest entity id in the file: new points are numbered after it.
    max_id: usize,
}

impl<'a> File<'a> {
    fn parse(text: &'a str) -> Result<Self, String> {
        let mut entities = BTreeMap::new();
        let mut max_id = 0usize;
        for line in text.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix('#') else {
                continue;
            };
            let Some((id, body)) = rest.split_once('=') else {
                continue;
            };
            let Ok(id) = id.trim().parse::<usize>() else {
                continue;
            };
            max_id = max_id.max(id);
            let body = body.trim().trim_end_matches(';').trim();
            // A complex entity `( A() B() )` carries nothing needed here.
            let Some(open) = body.find('(') else { continue };
            let name = body[..open].trim();
            if name.is_empty() || !body.ends_with(')') {
                continue;
            }
            entities.insert(
                id,
                Entity {
                    name,
                    args: split_args(&body[open + 1..body.len() - 1]),
                },
            );
        }
        if entities.is_empty() {
            return Err("no entity found: not a STEP data section".to_string());
        }
        Ok(File { entities, max_id })
    }

    fn get(&self, id: usize, name: &str) -> Result<&Entity<'a>, String> {
        let e = self
            .entities
            .get(&id)
            .ok_or_else(|| format!("#{id} is not in the file"))?;
        if e.name == name {
            Ok(e)
        } else {
            Err(format!("#{id} is a {}, expected a {name}", e.name))
        }
    }

    fn arg(e: &Entity<'a>, i: usize) -> Result<&'a str, String> {
        e.args
            .get(i)
            .copied()
            .ok_or_else(|| format!("a {} has no parameter {i}", e.name))
    }

    fn triple(&self, id: usize, name: &str) -> Result<V3, String> {
        let v = list(Self::arg(self.get(id, name)?, 1)?)?;
        match v.as_slice() {
            [x, y, z] => Ok([real(x)?, real(y)?, real(z)?]),
            _ => Err(format!("#{id}: expected three coordinates")),
        }
    }

    fn point(&self, id: usize) -> Result<V3, String> {
        self.triple(id, "CARTESIAN_POINT")
    }

    fn surface(&self, id: usize) -> Result<Surface, String> {
        let e = self
            .entities
            .get(&id)
            .ok_or_else(|| format!("#{id} is not in the file"))?;
        let placement = self.get(reference(Self::arg(e, 1)?)?, "AXIS2_PLACEMENT_3D")?;
        let origin = self.point(reference(Self::arg(placement, 1)?)?)?;
        let axis = unit(self.triple(reference(Self::arg(placement, 2)?)?, "DIRECTION")?)
            .ok_or_else(|| format!("#{id}: a zero axis"))?;
        let num = |i: usize| real(Self::arg(e, i)?);
        Ok(match e.name {
            "PLANE" => Surface::Plane { origin, axis },
            "CYLINDRICAL_SURFACE" => Surface::Cylinder {
                origin,
                axis,
                radius: num(2)?,
            },
            "CONICAL_SURFACE" => Surface::Cone {
                origin,
                axis,
                radius: num(2)?,
                half_angle: num(3)?,
            },
            "SPHERICAL_SURFACE" => Surface::Sphere {
                origin,
                radius: num(2)?,
            },
            "TOROIDAL_SURFACE" => Surface::Torus {
                origin,
                axis,
                major: num(2)?,
                minor: num(3)?,
            },
            other => {
                return Err(format!(
                    "#{id}: surface {other} is not one the kernel exports"
                ))
            }
        })
    }

    /// The `EDGE_CURVE` ids of each bound of a face, in the file's order.
    fn face_bounds(&self, face: &Entity<'a>) -> Result<Vec<Vec<usize>>, String> {
        let mut bounds = Vec::new();
        for bound in list(Self::arg(face, 1)?)? {
            let bound = self
                .entities
                .get(&reference(bound)?)
                .ok_or("a face bound is not in the file")?;
            let edge_loop = self.get(reference(Self::arg(bound, 1)?)?, "EDGE_LOOP")?;
            let mut edges = Vec::new();
            for oriented in list(Self::arg(edge_loop, 1)?)? {
                let oriented = self.get(reference(oriented)?, "ORIENTED_EDGE")?;
                edges.push(reference(Self::arg(oriented, 3)?)?);
            }
            bounds.push(edges);
        }
        Ok(bounds)
    }

    /// `EDGE_CURVE` id → the surfaces (entity ids) of the faces it bounds,
    /// in the order of the faces' ids.
    fn edge_surfaces(&self) -> Result<BTreeMap<usize, Vec<usize>>, String> {
        let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for face in self.entities.values().filter(|e| e.name == "ADVANCED_FACE") {
            let surface = reference(Self::arg(face, 2)?)?;
            for edge in self.face_bounds(face)?.into_iter().flatten() {
                out.entry(edge).or_default().push(surface);
            }
        }
        Ok(out)
    }
}

// ── What a file holds ───────────────────────────────────────────────────────

/// What one of the kernel's STEP files holds, counted from the file's own
/// entities — no reader in between.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileCensus {
    /// `MANIFOLD_SOLID_BREP` and `BREP_WITH_VOIDS` entities.
    pub solids: usize,
    /// `ADVANCED_FACE`s per surface type.
    pub faces_by_type: FaceCensus,
    /// DISTINCT surfaces per type: faces that lie on one surface in space
    /// count once. The rule and its tolerances are the OCCT sidecar's
    /// (`sidecars/occt/occt_boolean.tcl`, `same_surface`), so that this
    /// census and OCCT's census of the file as read count the same thing.
    pub surfaces_by_type: FaceCensus,
    /// Faces on a cylinder, a cone, a sphere or a torus that no edge closes
    /// along a seam: none of the face's edges is used twice by the face,
    /// and, on a cylinder, the face has at least two bounds (with one and
    /// no seam it cannot close around). These are the faces a reader that
    /// wants a seam has to cut.
    pub seamless_by_type: FaceCensus,
}

fn census_slot<'c>(c: &'c mut FaceCensus, s: &Surface) -> &'c mut usize {
    match s {
        Surface::Plane { .. } => &mut c.plane,
        Surface::Cylinder { .. } => &mut c.cylinder,
        Surface::Cone { .. } => &mut c.cone,
        Surface::Sphere { .. } => &mut c.sphere,
        Surface::Torus { .. } => &mut c.torus,
    }
}

/// Two surfaces of the file are one surface in space: lengths within 1e-6
/// of the file's unit plus 1e-9 of the coordinates involved, directions
/// within 1e-7 rad, an axis or a normal up to its sign (the sidecar's
/// `same_surface`).
fn same_surface(a: &Surface, b: &Surface) -> bool {
    const DIRECTION: f64 = 1e-7;
    let parallel = |x: V3, y: V3| norm(cross(x, y)) <= DIRECTION;
    let off_axis = |p: V3, origin: V3, axis: V3| radial(p, origin, axis).1;
    match (*a, *b) {
        (
            Surface::Plane {
                origin: o1,
                axis: n1,
            },
            Surface::Plane {
                origin: o2,
                axis: n2,
            },
        ) => {
            let (d1, d2) = (dot(n1, o1), dot(n2, o2));
            let sign = if dot(n1, n2) < 0.0 { -1.0 } else { 1.0 };
            parallel(n1, n2) && (d1 - sign * d2).abs() <= 1e-6 + 1e-9 * (d1.abs() + d2.abs())
        }
        (
            Surface::Cylinder {
                origin: o1,
                axis: x1,
                radius: r1,
            },
            Surface::Cylinder {
                origin: o2,
                axis: x2,
                radius: r2,
            },
        ) => {
            let tol = 1e-6 + 1e-9 * (norm(o1) + norm(o2) + r1 + r2);
            parallel(x1, x2) && (r1 - r2).abs() <= tol && off_axis(o2, o1, x1) <= tol
        }
        (
            Surface::Cone {
                origin: o1,
                axis: x1,
                radius: r1,
                half_angle: h1,
            },
            Surface::Cone {
                origin: o2,
                axis: x2,
                radius: r2,
                half_angle: h2,
            },
        ) => {
            // The reference circle closes at the apex, R·cot(angle) back
            // along the axis.
            let apex = |o: V3, x: V3, r: f64, h: f64| sub(o, scale(x, r * h.cos() / h.sin()));
            let (p1, p2) = (apex(o1, x1, r1, h1), apex(o2, x2, r2, h2));
            parallel(x1, x2)
                && (h1.abs() - h2.abs()).abs() <= DIRECTION
                && norm(sub(p1, p2)) <= 1e-6 + 1e-9 * (norm(p1) + norm(p2))
        }
        (
            Surface::Sphere {
                origin: o1,
                radius: r1,
            },
            Surface::Sphere {
                origin: o2,
                radius: r2,
            },
        ) => {
            let tol = 1e-6 + 1e-9 * (norm(o1) + norm(o2) + r1 + r2);
            (r1 - r2).abs() <= tol && norm(sub(o1, o2)) <= tol
        }
        (
            Surface::Torus {
                origin: o1,
                axis: x1,
                major: a1,
                minor: b1,
            },
            Surface::Torus {
                origin: o2,
                axis: x2,
                major: a2,
                minor: b2,
            },
        ) => {
            let tol = 1e-6 + 1e-9 * (norm(o1) + norm(o2) + a1 + a2);
            parallel(x1, x2)
                && (a1 - a2).abs() <= tol
                && (b1 - b2).abs() <= tol
                && norm(sub(o1, o2)) <= tol
        }
        _ => false,
    }
}

/// Count what one of the kernel's STEP files holds (see [`FileCensus`]).
/// `Err` when the file is not one the kernel wrote.
pub fn file_census(step_text: &str) -> Result<FileCensus, String> {
    let file = File::parse(step_text)?;
    let mut census = FileCensus::default();
    let mut seen: Vec<Surface> = Vec::new();
    for e in file.entities.values() {
        match e.name {
            "MANIFOLD_SOLID_BREP" | "BREP_WITH_VOIDS" => census.solids += 1,
            "ADVANCED_FACE" => {
                let surface = file.surface(reference(File::arg(e, 2)?)?)?;
                *census_slot(&mut census.faces_by_type, &surface) += 1;
                if !seen.iter().any(|s| same_surface(s, &surface)) {
                    seen.push(surface);
                    *census_slot(&mut census.surfaces_by_type, &surface) += 1;
                }
                let bounds = file.face_bounds(e)?;
                let mut edges: Vec<usize> = bounds.iter().flatten().copied().collect();
                edges.sort_unstable();
                let has_seam = edges.windows(2).any(|w| w[0] == w[1]);
                let can_close = match surface {
                    Surface::Plane { .. } => false,
                    Surface::Cylinder { .. } => bounds.len() >= 2,
                    _ => true,
                };
                if can_close && !has_seam {
                    *census_slot(&mut census.seamless_by_type, &surface) += 1;
                }
            }
            _ => {}
        }
    }
    Ok(census)
}

/// One cubic Bézier piece of a rewritten curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cubic(pub [V3; 4]);

impl Cubic {
    pub fn at(&self, t: f64) -> V3 {
        let [a, b, c, d] = self.0;
        let s = 1.0 - t;
        let mut p = scale(a, s * s * s);
        p = add(p, scale(b, 3.0 * s * s * t));
        p = add(p, scale(c, 3.0 * s * t * t));
        add(p, scale(d, t * t * t))
    }
}

enum CurveOutcome {
    Refined(Vec<Cubic>),
    OffSurface,
    DoubledBack,
    Unrefined,
}

/// Refine one polyline lying on `s1` ∩ `s2`, and add what it measures to
/// `stats`.
fn refine_polyline(
    points: &[V3],
    s1: &Surface,
    s2: &Surface,
    density: usize,
    stats: &mut RefineStats,
) -> CurveOutcome {
    let mut on_surface = true;
    for &p in points {
        let d = s1.signed_distance(p).abs().max(s2.signed_distance(p).abs());
        stats.max_residual = stats.max_residual.max(d);
        on_surface &= d <= on_surface_tolerance(p);
    }
    // Samples in order along one arc make chords that turn a little at each
    // sample. Two consecutive chords at more than a right angle are a
    // polyline that turns back on itself.
    let chords: Vec<V3> = points
        .windows(2)
        .map(|w| sub(w[1], w[0]))
        .filter(|c| norm(*c) > 0.0)
        .collect();
    let doubled_back = chords.windows(2).any(|w| dot(w[0], w[1]) <= 0.0);
    // The file's own sampling error: each chord's midpoint against the curve.
    // A point is taken for the curve's only within half a chord of where the
    // iteration started; a chord that turns too far for the arc it samples
    // to be known is counted by its ratio below.
    let mut dense: Vec<V3> = vec![points[0]];
    let mut converged = true;
    let mut coarse = false;
    for w in points.windows(2) {
        let (p, q) = (w[0], w[1]);
        let chord = sub(q, p);
        let c = norm(chord);
        let Some(t) = unit(chord) else { continue };
        stats.chords += 1;
        stats.length += c;
        let near = |m: V3| project_pair(s1, s2, m, t).filter(|x| norm(sub(*x, m)) <= 0.5 * c);
        match near(add(p, scale(chord, 0.5))) {
            Some(x) => {
                let s = norm(sub(x, add(p, scale(chord, 0.5))));
                stats.max_sagitta = stats.max_sagitta.max(s);
                stats.sagitta_area += s * c;
                stats.max_sagitta_over_chord = stats.max_sagitta_over_chord.max(s / c);
                coarse |= s / c > MAX_SAGITTA_OVER_CHORD;
            }
            None => converged = false,
        }
        for k in 1..density {
            match near(add(p, scale(chord, k as f64 / density as f64))) {
                Some(x) => dense.push(x),
                None => converged = false,
            }
        }
        dense.push(q);
    }
    if !on_surface {
        return CurveOutcome::OffSurface;
    }
    if doubled_back {
        return CurveOutcome::DoubledBack;
    }
    stats.coarse += usize::from(coarse);
    if !converged || dense.len() < 2 {
        return CurveOutcome::Unrefined;
    }
    // The curve's direction at each point, along the polyline.
    let n = dense.len() - 1;
    let mut tangents = Vec::with_capacity(dense.len());
    for i in 0..=n {
        let along = sub(dense[(i + 1).min(n)], dense[i.saturating_sub(1)]);
        let t = match (s1.normal(dense[i]), s2.normal(dense[i])) {
            (Some(a), Some(b)) => {
                let x = cross(a, b);
                (norm(x) > 1e-6).then(|| unit(x)).flatten()
            }
            _ => None,
        };
        let Some(t) = t else {
            return CurveOutcome::Unrefined;
        };
        tangents.push(if dot(t, along) < 0.0 {
            scale(t, -1.0)
        } else {
            t
        });
    }
    let mut cubics = Vec::with_capacity(n);
    for i in 0..n {
        let (p, q) = (dense[i], dense[i + 1]);
        let chord = sub(q, p);
        let c = norm(chord);
        let Some(t) = unit(chord) else { continue };
        let cubic = Cubic([
            p,
            add(p, scale(tangents[i], c / 3.0)),
            sub(q, scale(tangents[i + 1], c / 3.0)),
            q,
        ]);
        let mid = cubic.at(0.5);
        match project_pair(s1, s2, mid, t) {
            Some(x) => {
                let s = norm(sub(x, mid));
                stats.max_sagitta_refined = stats.max_sagitta_refined.max(s);
                stats.sagitta_area_refined += s * c;
            }
            None => return CurveOutcome::Unrefined,
        }
        cubics.push(cubic);
    }
    if cubics.is_empty() {
        return CurveOutcome::Unrefined;
    }
    CurveOutcome::Refined(cubics)
}

/// Rewrite the sampled curves of one of the kernel's STEP files (see the
/// module docs). `density` ≥ 1 is the number of cubic pieces written per
/// chord. `Err` when the file is not one the kernel wrote.
pub fn refine_sampled_curves(step_text: &str, density: usize) -> Result<Refined, String> {
    let density = density.max(1);
    let file = File::parse(step_text)?;
    let edge_surfaces = file.edge_surfaces()?;
    // Sampled curve id → the edge that carries it.
    let mut curve_edge: BTreeMap<usize, usize> = BTreeMap::new();
    for (&id, e) in &file.entities {
        if e.name == "EDGE_CURVE" {
            curve_edge.insert(reference(File::arg(e, 3)?)?, id);
        }
    }

    let mut stats = RefineStats::default();
    let mut next_id = file.max_id + 1;
    let mut appended = String::new();
    let mut replaced: BTreeMap<usize, String> = BTreeMap::new();
    let sampled = file
        .entities
        .iter()
        .filter(|(_, e)| e.name == "B_SPLINE_CURVE_WITH_KNOTS");
    for (&id, e) in sampled {
        if real(File::arg(e, 1)?)? != 1.0 {
            continue;
        }
        stats.curves += 1;
        let points: Vec<V3> = list(File::arg(e, 2)?)?
            .into_iter()
            .map(|r| file.point(reference(r)?))
            .collect::<Result<_, _>>()?;
        if points.len() < 2 {
            stats.unrefined += 1;
            continue;
        }
        let surfaces = curve_edge
            .get(&id)
            .and_then(|edge| edge_surfaces.get(edge))
            .map(Vec::as_slice);
        let (s1, s2) = match surfaces {
            Some(&[a, b]) if a != b => (file.surface(a)?, file.surface(b)?),
            _ => {
                stats.unrefined += 1;
                continue;
            }
        };
        match refine_polyline(&points, &s1, &s2, density, &mut stats) {
            CurveOutcome::OffSurface => stats.off_surface += 1,
            CurveOutcome::DoubledBack => stats.doubled_back += 1,
            CurveOutcome::Unrefined => stats.unrefined += 1,
            CurveOutcome::Refined(cubics) => {
                stats.refined += 1;
                // One C¹ B-spline: double interior knots at the cumulative
                // chord lengths; its control points are the inner Bézier
                // points of every piece between the two end points.
                let mut control = vec![cubics[0].0[0]];
                let mut knots = vec![0.0f64];
                for c in &cubics {
                    control.push(c.0[1]);
                    control.push(c.0[2]);
                    knots.push(knots[knots.len() - 1] + norm(sub(c.0[3], c.0[0])));
                }
                control.push(cubics[cubics.len() - 1].0[3]);
                let mut refs = Vec::with_capacity(control.len());
                for p in control {
                    appended.push_str(&format!(
                        "#{next_id} = CARTESIAN_POINT('',({},{},{}));\n",
                        step_real(p[0]),
                        step_real(p[1]),
                        step_real(p[2])
                    ));
                    refs.push(format!("#{next_id}"));
                    next_id += 1;
                }
                let last = knots.len() - 1;
                let mults: Vec<&str> = (0..=last)
                    .map(|i| if i == 0 || i == last { "4" } else { "2" })
                    .collect();
                let knots: Vec<String> = knots.iter().map(|&k| step_real(k)).collect();
                replaced.insert(
                    id,
                    format!(
                        "#{id} = B_SPLINE_CURVE_WITH_KNOTS('',3,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.);",
                        refs.join(","),
                        mults.join(","),
                        knots.join(",")
                    ),
                );
            }
        }
    }

    // Write the file back: each replaced statement in place, the new points
    // before the data section's end.
    let mut text = String::with_capacity(step_text.len() + appended.len());
    let mut in_data = false;
    let mut placed = false;
    for line in step_text.lines() {
        let trimmed = line.trim();
        if trimmed == "DATA;" {
            in_data = true;
        } else if in_data && trimmed == "ENDSEC;" {
            text.push_str(&appended);
            in_data = false;
            placed = true;
        }
        let id = trimmed
            .strip_prefix('#')
            .and_then(|r| r.split_once('='))
            .and_then(|(id, _)| id.trim().parse::<usize>().ok());
        match id.and_then(|id| replaced.get(&id)) {
            Some(new) => text.push_str(new),
            None => text.push_str(line),
        }
        text.push('\n');
    }
    if !placed && !appended.is_empty() {
        return Err("the file has no DATA section to add points to".to_string());
    }
    Ok(Refined { text, stats })
}

#[cfg(test)]
mod tests {
    use super::*;

    const Z: V3 = [0.0, 0.0, 1.0];
    const O: V3 = [0.0, 0.0, 0.0];

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn signed_distances_and_normals_of_the_five_surfaces() {
        let p = [3.0, 4.0, 2.0]; // 5 from the z axis, height 2
        let plane = Surface::Plane {
            origin: [0.0, 0.0, 0.5],
            axis: Z,
        };
        assert!(close(plane.signed_distance(p), 1.5, 1e-15));
        assert_eq!(plane.normal(p), Some(Z));

        let cyl = Surface::Cylinder {
            origin: O,
            axis: Z,
            radius: 4.0,
        };
        assert!(close(cyl.signed_distance(p), 1.0, 1e-15));
        let n = cyl.normal(p).unwrap();
        assert!(close(n[0], 0.6, 1e-15) && close(n[1], 0.8, 1e-15) && n[2] == 0.0);
        assert_eq!(cyl.normal([0.0, 0.0, 7.0]), None);

        // Radius 1 at z = 0, 45°: radius 3 at z = 2, so p is 2 outside along
        // the radius and √2 along the cone's normal.
        let cone = Surface::Cone {
            origin: O,
            axis: Z,
            radius: 1.0,
            half_angle: std::f64::consts::FRAC_PI_4,
        };
        assert!(close(cone.signed_distance(p), 2f64.sqrt(), 1e-14));
        let n = cone.normal(p).unwrap();
        assert!(close(norm(n), 1.0, 1e-15) && close(n[2], -(0.5f64.sqrt()), 1e-15));

        let sphere = Surface::Sphere {
            origin: O,
            radius: 5.0,
        };
        assert!(close(sphere.signed_distance(p), 29f64.sqrt() - 5.0, 1e-14));

        // Tube of radius 1 about the circle of radius 5 in z = 0: p is 2
        // above a point of that circle.
        let torus = Surface::Torus {
            origin: O,
            axis: Z,
            major: 5.0,
            minor: 1.0,
        };
        assert!(close(torus.signed_distance(p), 1.0, 1e-14));
        assert_eq!(torus.normal(p), Some(Z));
    }

    /// The unit cylinder about z and the sphere of radius 2 meet in the
    /// circles z = ±√3.
    fn cylinder_and_sphere() -> (Surface, Surface) {
        (
            Surface::Cylinder {
                origin: O,
                axis: Z,
                radius: 1.0,
            },
            Surface::Sphere {
                origin: O,
                radius: 2.0,
            },
        )
    }

    fn on_circle(angle: f64) -> V3 {
        [angle.cos(), angle.sin(), 3f64.sqrt()]
    }

    #[test]
    fn a_chord_midpoint_projects_onto_the_curve_in_its_normal_plane() {
        let (cyl, sphere) = cylinder_and_sphere();
        let (p, q) = (on_circle(0.0), on_circle(0.4));
        let m = scale(add(p, q), 0.5);
        let t = unit(sub(q, p)).unwrap();
        let x = project_pair(&cyl, &sphere, m, t).unwrap();
        let want = on_circle(0.2);
        assert!(norm(sub(x, want)) < 1e-13, "{x:?} vs {want:?}");
        // Sagitta of a chord of a unit circle: 1 − cos(θ/2).
        assert!(close(norm(sub(x, m)), 1.0 - 0.2f64.cos(), 1e-13));

        // Two surfaces that do not meet near the point: no projection.
        let far = Surface::Sphere {
            origin: [10.0, 0.0, 0.0],
            radius: 1.0,
        };
        assert_eq!(project_pair(&cyl, &far, m, t), None);
        // A surface with itself has no curve.
        assert_eq!(project_pair(&cyl, &cyl, m, t), None);
    }

    /// A file of two faces, a cylinder's and a sphere's, sharing one sampled
    /// edge through `points`; as much of a STEP file as the refinement reads.
    fn file_with_edge(points: &[V3], second_surface: &str) -> String {
        let mut s = String::from("ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n");
        s.push_str("#1 = CARTESIAN_POINT('',(0.,0.,0.));\n");
        s.push_str("#2 = DIRECTION('',(0.,0.,1.));\n");
        s.push_str("#3 = DIRECTION('',(1.,0.,0.));\n");
        s.push_str("#4 = AXIS2_PLACEMENT_3D('',#1,#2,#3);\n");
        s.push_str("#5 = CYLINDRICAL_SURFACE('',#4,1.);\n");
        s.push_str(&format!("#6 = {second_surface};\n"));
        let mut refs = Vec::new();
        for (i, p) in points.iter().enumerate() {
            let id = 100 + i;
            s.push_str(&format!(
                "#{id} = CARTESIAN_POINT('',({},{},{}));\n",
                step_real(p[0]),
                step_real(p[1]),
                step_real(p[2])
            ));
            refs.push(format!("#{id}"));
        }
        let n = points.len();
        let mults: Vec<&str> = (0..n)
            .map(|i| if i == 0 || i == n - 1 { "2" } else { "1" })
            .collect();
        let knots: Vec<String> = (0..n).map(|i| format!("{i}.")).collect();
        s.push_str(&format!(
            "#10 = B_SPLINE_CURVE_WITH_KNOTS('',1,({}),.UNSPECIFIED.,.F.,.F.,({}),({}),.UNSPECIFIED.);\n",
            refs.join(","),
            mults.join(","),
            knots.join(",")
        ));
        s.push_str("#11 = VERTEX_POINT('',#100);\n");
        s.push_str(&format!("#12 = VERTEX_POINT('',#{});\n", 100 + n - 1));
        s.push_str("#13 = EDGE_CURVE('',#11,#12,#10,.T.);\n");
        s.push_str("#14 = ORIENTED_EDGE('',*,*,#13,.T.);\n");
        s.push_str("#15 = ORIENTED_EDGE('',*,*,#13,.F.);\n");
        s.push_str("#16 = EDGE_LOOP('',(#14));\n#17 = EDGE_LOOP('',(#15));\n");
        s.push_str("#18 = FACE_OUTER_BOUND('',#16,.T.);\n#19 = FACE_BOUND('',#17,.T.);\n");
        s.push_str(
            "#20 = ADVANCED_FACE('',(#18),#5,.T.);\n#21 = ADVANCED_FACE('',(#19),#6,.F.);\n",
        );
        s.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
        s
    }

    const SPHERE: &str = "SPHERICAL_SURFACE('',#4,2.)";

    /// The Bézier pieces of the one rewritten curve of a refined file.
    fn cubics_of(text: &str) -> Vec<Cubic> {
        let file = File::parse(text).unwrap();
        let e = file.get(10, "B_SPLINE_CURVE_WITH_KNOTS").unwrap();
        assert_eq!(e.args[1], "3", "the curve was not rewritten: {:?}", e.args);
        let control: Vec<V3> = list(e.args[2])
            .unwrap()
            .into_iter()
            .map(|r| file.point(reference(r).unwrap()).unwrap())
            .collect();
        let knots: Vec<f64> = list(e.args[7])
            .unwrap()
            .into_iter()
            .map(|k| real(k).unwrap())
            .collect();
        let mults = list(e.args[6]).unwrap();
        let pieces = knots.len() - 1;
        assert_eq!(control.len(), 2 * pieces + 2);
        assert_eq!(mults.len(), knots.len());
        assert_eq!((mults[0], mults[pieces]), ("4", "4"));
        assert!(mults[1..pieces].iter().all(|m| *m == "2"));
        // Double interior knots: the junction of two pieces is the point
        // dividing the control points on either side by the knot spans.
        let span = |i: usize| knots[i + 1] - knots[i];
        let junction = |i: usize| {
            if i == 0 {
                control[0]
            } else if i == pieces {
                control[2 * pieces + 1]
            } else {
                let (before, after) = (control[2 * i], control[2 * i + 1]);
                let (h0, h1) = (span(i - 1), span(i));
                scale(add(scale(before, h1), scale(after, h0)), 1.0 / (h0 + h1))
            }
        };
        (0..pieces)
            .map(|i| {
                Cubic([
                    junction(i),
                    control[2 * i + 1],
                    control[2 * i + 2],
                    junction(i + 1),
                ])
            })
            .collect()
    }

    fn distance_from_circle(p: V3) -> f64 {
        (p[0].hypot(p[1]) - 1.0).hypot(p[2] - 3f64.sqrt())
    }

    #[test]
    fn a_sampled_arc_becomes_a_cubic_that_follows_the_curve() {
        // A quarter of the circle in four chords of 22.5°.
        let step = std::f64::consts::FRAC_PI_2 / 4.0;
        let points: Vec<V3> = (0..=4).map(|i| on_circle(i as f64 * step)).collect();
        let text = file_with_edge(&points, SPHERE);
        let sagitta = 1.0 - (step / 2.0).cos();

        let r = refine_sampled_curves(&text, 1).unwrap();
        let s = r.stats;
        assert_eq!(
            (s.curves, s.chords, s.refined, s.off_surface, s.unrefined),
            (1, 4, 1, 0, 0)
        );
        assert!(s.max_residual < 1e-14);
        assert!(close(s.max_sagitta, sagitta, 1e-13), "{}", s.max_sagitta);
        // Chords of 22.5° turn further than the measured regime: the curve
        // is refined and counted.
        assert!(close(
            s.max_sagitta_over_chord,
            (step / 4.0).tan() / 2.0,
            1e-13
        ));
        assert_eq!((s.coarse, s.doubled_back), (1, 0));
        assert!(close(s.sagitta_area, s.max_sagitta * s.length, 1e-13));
        // Every piece passes through its two samples and stays a hundred
        // times closer to the circle than its chord did: θ⁴/128 against
        // θ²/8 for a chord of angle θ.
        let cubics = cubics_of(&r.text);
        assert_eq!(cubics.len(), 4);
        let mut worst = 0.0f64;
        for (i, c) in cubics.iter().enumerate() {
            assert!(norm(sub(c.at(0.0), points[i])) < 1e-13);
            assert!(norm(sub(c.at(1.0), points[i + 1])) < 1e-13);
            for k in 0..=16 {
                worst = worst.max(distance_from_circle(c.at(k as f64 / 16.0)));
            }
        }
        assert!(
            worst < sagitta * 1e-2,
            "cubic {worst:e} vs chord {sagitta:e}"
        );
        assert!(close(worst, step.powi(4) / 128.0, 2e-6), "{worst:e}");
        assert!(close(s.max_sagitta_refined, worst, 1e-12));

        // Twice the pieces: a sixteenth of the error (fourth order).
        let r2 = refine_sampled_curves(&text, 2).unwrap();
        assert_eq!(cubics_of(&r2.text).len(), 8);
        let ratio = s.max_sagitta_refined / r2.stats.max_sagitta_refined;
        assert!((12.0..20.0).contains(&ratio), "ratio {ratio}");
        // The rest of the file is untouched.
        for line in text.lines().filter(|l| !l.starts_with("#10 ")) {
            assert!(r2.text.contains(line), "lost `{line}`");
        }
        assert!(r2.text.trim_end().ends_with("END-ISO-10303-21;"));
    }

    #[test]
    fn a_point_off_its_surfaces_is_reported_and_its_curve_left_as_written() {
        let step = 0.2;
        let mut points: Vec<V3> = (0..=3).map(|i| on_circle(i as f64 * step)).collect();
        points[2][2] += 1e-4;
        let text = file_with_edge(&points, SPHERE);
        let r = refine_sampled_curves(&text, 2).unwrap();
        assert_eq!(
            (r.stats.curves, r.stats.refined, r.stats.off_surface),
            (1, 0, 1)
        );
        assert!(r.stats.max_residual > 5e-5 && r.stats.max_residual < 2e-4);
        assert_eq!(r.text, text, "an unrefined file must come back as written");
    }

    #[test]
    fn a_curve_without_two_distinct_surfaces_is_left_as_written() {
        let points: Vec<V3> = (0..=3).map(|i| on_circle(i as f64 * 0.2)).collect();
        // Both faces on the cylinder's own surface entity.
        let text = file_with_edge(&points, SPHERE).replace(
            "#21 = ADVANCED_FACE('',(#19),#6,.F.);",
            "#21 = ADVANCED_FACE('',(#19),#5,.F.);",
        );
        let r = refine_sampled_curves(&text, 1).unwrap();
        assert_eq!(
            (r.stats.curves, r.stats.refined, r.stats.unrefined),
            (1, 0, 1)
        );
        assert_eq!(r.text, text);

        // The same cylinder as a second entity: tangent everywhere, so the
        // iteration has no curve to land on.
        let text = file_with_edge(&points, "CYLINDRICAL_SURFACE('',#4,1.)");
        let r = refine_sampled_curves(&text, 1).unwrap();
        assert_eq!((r.stats.refined, r.stats.unrefined), (0, 1));

        // A file with no sampled curve comes back unchanged.
        let plain = text.replace(
            "B_SPLINE_CURVE_WITH_KNOTS('',1,",
            "B_SPLINE_CURVE_WITH_KNOTS('',3,",
        );
        let r = refine_sampled_curves(&plain, 1).unwrap();
        assert_eq!(r.stats, RefineStats::default());
        assert_eq!(r.text, plain);
        assert!(refine_sampled_curves("not a step file", 1).is_err());
    }

    /// The turn of a chord of a circle whose sagitta is `ratio` of its
    /// length: sagitta / chord = tan(θ/4) / 2.
    fn turn_of(ratio: f64) -> f64 {
        4.0 * (2.0 * ratio).atan()
    }

    /// The bound is a measurement of one run, not a tunable: a change of
    /// it is a claim that the refinement was measured on coarser chords.
    #[test]
    fn the_measured_regime_is_a_twelve_degree_chord() {
        assert_eq!(MAX_SAGITTA_OVER_CHORD, 0.0262);
        // sagitta / chord of a circle's chord that turns θ is tan(θ/4)/2.
        let at = |degrees: f64| (degrees.to_radians() / 4.0).tan() / 2.0;
        assert!(at(11.9) < MAX_SAGITTA_OVER_CHORD && MAX_SAGITTA_OVER_CHORD < at(12.1));
    }

    #[test]
    fn a_chord_at_the_bound_is_refined_quietly_and_one_beyond_it_is_counted() {
        let at = |turn: f64| {
            let points: Vec<V3> = (0..=3).map(|i| on_circle(i as f64 * turn)).collect();
            refine_sampled_curves(&file_with_edge(&points, SPHERE), 4)
                .unwrap()
                .stats
        };
        let inside = at(turn_of(MAX_SAGITTA_OVER_CHORD * 0.999));
        assert_eq!((inside.refined, inside.coarse), (1, 0));
        assert!(close(
            inside.max_sagitta_over_chord,
            MAX_SAGITTA_OVER_CHORD * 0.999,
            1e-12
        ));
        // Just beyond: still refined — the cubic is written — and counted.
        let beyond = at(turn_of(MAX_SAGITTA_OVER_CHORD * 1.001));
        assert_eq!((beyond.refined, beyond.coarse), (1, 1));
        assert!(beyond.max_sagitta_over_chord > MAX_SAGITTA_OVER_CHORD);
        // One coarse chord among fine ones counts its curve once.
        let mut points: Vec<V3> = (0..=3).map(|i| on_circle(i as f64 * 0.1)).collect();
        points.push(on_circle(0.3 + turn_of(0.05)));
        let mixed = refine_sampled_curves(&file_with_edge(&points, SPHERE), 4)
            .unwrap()
            .stats;
        assert_eq!((mixed.curves, mixed.refined, mixed.coarse), (1, 1, 1));
        assert!(close(mixed.max_sagitta_over_chord, 0.05, 1e-12));
    }

    #[test]
    fn a_polyline_that_turns_back_on_itself_is_left_as_written_and_counted() {
        // Every point on the curve, the middle two out of order.
        let points: Vec<V3> = [0.0, 0.2, 0.1, 0.3].iter().map(|&a| on_circle(a)).collect();
        let text = file_with_edge(&points, SPHERE);
        let r = refine_sampled_curves(&text, 4).unwrap();
        let s = r.stats;
        assert_eq!(
            (
                s.curves,
                s.refined,
                s.doubled_back,
                s.off_surface,
                s.unrefined
            ),
            (1, 0, 1, 0, 0)
        );
        assert_eq!(r.text, text);
        // A repeated point is not a turn.
        let points: Vec<V3> = [0.0, 0.1, 0.1, 0.2].iter().map(|&a| on_circle(a)).collect();
        let s = refine_sampled_curves(&file_with_edge(&points, SPHERE), 4)
            .unwrap()
            .stats;
        assert_eq!((s.refined, s.doubled_back, s.chords), (1, 0, 2));
    }

    #[test]
    fn a_curve_through_a_point_where_its_surfaces_touch_is_left_as_written() {
        // Viviani's curve: the unit cylinder about z and the sphere of
        // radius 2 about (−1, 0, 0) touch at (1, 0, 0), where the curve
        // crosses itself and n₁ × n₂ vanishes.
        let sphere = "SPHERICAL_SURFACE('',#7,2.);\n\
                      #7 = AXIS2_PLACEMENT_3D('',#8,#2,#3);\n\
                      #8 = CARTESIAN_POINT('',(-1.,0.,0.))";
        let viviani = |t: f64| [t.cos(), t.sin(), 2.0 * (t / 2.0).sin()];
        let through: Vec<V3> = [-0.3, -0.15, 0.0, 0.15, 0.3]
            .iter()
            .map(|&t| viviani(t))
            .collect();
        let text = file_with_edge(&through, sphere);
        let r = refine_sampled_curves(&text, 4).unwrap();
        let s = r.stats;
        assert!(s.max_residual < 1e-14, "{}", s.max_residual);
        assert_eq!(
            (
                s.curves,
                s.refined,
                s.unrefined,
                s.off_surface,
                s.doubled_back
            ),
            (1, 0, 1, 0, 0)
        );
        assert_eq!(r.text, text);
        // The same curve away from that point is refined.
        let beside: Vec<V3> = [0.6, 0.7, 0.8, 0.9].iter().map(|&t| viviani(t)).collect();
        let s = refine_sampled_curves(&file_with_edge(&beside, sphere), 4)
            .unwrap()
            .stats;
        assert_eq!((s.refined, s.unrefined), (1, 0));
    }

    #[test]
    fn a_closed_curve_is_refined_through_its_closing_point() {
        // The whole circle in 36 chords; the last point is the first.
        let step = std::f64::consts::TAU / 36.0;
        let mut points: Vec<V3> = (0..36).map(|i| on_circle(i as f64 * step)).collect();
        points.push(points[0]);
        let r = refine_sampled_curves(&file_with_edge(&points, SPHERE), 1).unwrap();
        let s = r.stats;
        assert_eq!(
            (s.curves, s.chords, s.refined, s.coarse, s.doubled_back),
            (1, 36, 1, 0, 0)
        );
        let cubics = cubics_of(&r.text);
        assert_eq!(cubics.len(), 36);
        assert!(norm(sub(cubics[35].at(1.0), cubics[0].at(0.0))) < 1e-13);
        let mut worst = 0.0f64;
        for c in &cubics {
            for k in 0..=8 {
                worst = worst.max(distance_from_circle(c.at(k as f64 / 8.0)));
            }
        }
        assert!(close(worst, step.powi(4) / 128.0, 1e-7), "{worst:e}");
        // The two ends leave and arrive along one tangent: the curve closes
        // smoothly.
        let leaving = unit(sub(cubics[0].0[1], cubics[0].0[0])).unwrap();
        let arriving = unit(sub(cubics[35].0[3], cubics[35].0[2])).unwrap();
        assert!(norm(sub(leaving, arriving)) < 1e-12);
    }

    /// A kept file of the parity run of 2026-12-30: the intersection of two
    /// cylinders, a solid of two planes and two cylinder faces whose curved
    /// edges are eleven sampled curves.
    const TWO_CYLINDERS: &str =
        include_str!("../../corpora/occt_parity_cylinder_cylinder_intersection.step");

    fn count(text: &str, entity: &str) -> usize {
        text.matches(&format!("= {entity}(")).count()
    }

    #[test]
    fn a_real_file_keeps_its_topology_and_is_rewritten_the_same_way_every_time() {
        let first = refine_sampled_curves(TWO_CYLINDERS, 4).unwrap();
        let s = first.stats;
        assert_eq!(
            (
                s.curves,
                s.refined,
                s.off_surface,
                s.unrefined,
                s.coarse,
                s.doubled_back
            ),
            (11, 11, 0, 0, 0, 0)
        );
        assert!(s.max_residual < 1e-9, "{}", s.max_residual);
        assert!(
            s.max_sagitta_over_chord > 0.0 && s.max_sagitta_over_chord < MAX_SAGITTA_OVER_CHORD
        );
        assert!(s.max_sagitta_refined < 1e-3 * s.max_sagitta);
        // Only curves and their points change: every vertex, edge, face and
        // solid of the file is still there, once.
        for entity in [
            "VERTEX_POINT",
            "EDGE_CURVE",
            "ORIENTED_EDGE",
            "EDGE_LOOP",
            "FACE_OUTER_BOUND",
            "ADVANCED_FACE",
            "CLOSED_SHELL",
            "MANIFOLD_SOLID_BREP",
            "B_SPLINE_CURVE_WITH_KNOTS",
            "CYLINDRICAL_SURFACE",
            "PLANE",
        ] {
            let before = count(TWO_CYLINDERS, entity);
            assert!(before > 0, "the file has no {entity}");
            assert_eq!(count(&first.text, entity), before, "{entity}");
        }
        assert_eq!(
            first
                .text
                .matches("B_SPLINE_CURVE_WITH_KNOTS('',3,")
                .count(),
            11
        );
        assert_eq!(file_census(&first.text), file_census(TWO_CYLINDERS));
        // The same bytes every time, and no entity id twice.
        for _ in 0..8 {
            assert!(refine_sampled_curves(TWO_CYLINDERS, 4).unwrap() == first);
        }
        let mut ids: Vec<&str> = first
            .text
            .lines()
            .filter_map(|l| {
                l.strip_prefix('#')?
                    .split_once('=')
                    .map(|(id, _)| id.trim())
            })
            .collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    fn faces(plane: usize, cylinder: usize) -> FaceCensus {
        FaceCensus {
            plane,
            cylinder,
            ..FaceCensus::default()
        }
    }

    #[test]
    fn a_file_is_counted_from_its_own_entities() {
        // The kept file: two planes and two cylinders, one face on each;
        // each cylinder face has one bound, so none can close around.
        assert_eq!(
            file_census(TWO_CYLINDERS),
            Ok(FileCensus {
                solids: 1,
                faces_by_type: faces(2, 2),
                surfaces_by_type: faces(2, 2),
                seamless_by_type: faces(0, 0),
            })
        );

        // Three faces on one cylinder in space, written as two surface
        // entities: a band between two circles with no seam, a face closed
        // by a seam (its edge #22 used twice), and a patch with one bound.
        let text = "ISO-10303-21;\nHEADER;\nENDSEC;\nDATA;\n\
            #1 = CARTESIAN_POINT('',(0.,0.,0.));\n\
            #2 = DIRECTION('',(0.,0.,1.));\n\
            #3 = DIRECTION('',(1.,0.,0.));\n\
            #4 = AXIS2_PLACEMENT_3D('',#1,#2,#3);\n\
            #5 = CYLINDRICAL_SURFACE('',#4,1.);\n\
            #6 = CARTESIAN_POINT('',(0.,0.,5.));\n\
            #7 = DIRECTION('',(0.,0.,-1.));\n\
            #8 = AXIS2_PLACEMENT_3D('',#6,#7,#3);\n\
            #9 = CYLINDRICAL_SURFACE('',#8,1.);\n\
            #10 = PLANE('',#4);\n\
            #30 = ORIENTED_EDGE('',*,*,#20,.T.);\n\
            #31 = ORIENTED_EDGE('',*,*,#21,.T.);\n\
            #32 = ORIENTED_EDGE('',*,*,#22,.T.);\n\
            #33 = ORIENTED_EDGE('',*,*,#22,.F.);\n\
            #34 = ORIENTED_EDGE('',*,*,#23,.T.);\n\
            #35 = ORIENTED_EDGE('',*,*,#24,.T.);\n\
            #40 = EDGE_LOOP('',(#30));\n\
            #41 = EDGE_LOOP('',(#31));\n\
            #42 = EDGE_LOOP('',(#31,#32,#34,#33));\n\
            #43 = EDGE_LOOP('',(#35));\n\
            #50 = FACE_OUTER_BOUND('',#40,.T.);\n\
            #51 = FACE_BOUND('',#41,.T.);\n\
            #52 = FACE_OUTER_BOUND('',#42,.T.);\n\
            #53 = FACE_OUTER_BOUND('',#43,.T.);\n\
            #54 = FACE_OUTER_BOUND('',#40,.T.);\n\
            #60 = ADVANCED_FACE('',(#50,#51),#5,.T.);\n\
            #61 = ADVANCED_FACE('',(#52),#9,.T.);\n\
            #62 = ADVANCED_FACE('',(#53),#5,.T.);\n\
            #63 = ADVANCED_FACE('',(#54),#10,.T.);\n\
            #70 = CLOSED_SHELL('',(#60,#61,#62,#63));\n\
            #71 = MANIFOLD_SOLID_BREP('',#70);\n\
            #72 = BREP_WITH_VOIDS('',#70,(#70));\n\
            ENDSEC;\nEND-ISO-10303-21;\n";
        assert_eq!(
            file_census(text),
            Ok(FileCensus {
                solids: 2,
                faces_by_type: faces(1, 3),
                surfaces_by_type: faces(1, 1),
                seamless_by_type: faces(0, 1),
            })
        );
        // A cylinder of another radius, or about another axis, is another
        // surface.
        for other in [
            "#9 = CYLINDRICAL_SURFACE('',#8,1.001);",
            "#6 = CARTESIAN_POINT('',(0.5,0.,5.));",
        ] {
            let id = other.split(' ').next().unwrap();
            let moved: String = text
                .lines()
                .map(|l| {
                    if l.starts_with(&format!("{id} ")) {
                        other
                    } else {
                        l
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                file_census(&moved).unwrap().surfaces_by_type,
                faces(1, 2),
                "{other}"
            );
        }
        assert!(file_census("not a step file").is_err());
    }

    #[test]
    fn step_reals_always_carry_a_decimal_point() {
        for x in [0.0, 1.0, -2.5e-7, 1.0e21, 123456.789] {
            let s = step_real(x);
            assert!(s.contains('.') && s.contains('E'), "{s}");
            assert_eq!(s.parse::<f64>().unwrap(), x);
        }
    }
}
