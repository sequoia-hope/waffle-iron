//! Print-only census of the grid §4.1.1 would give each curved face
//! (`YANG_S1_LEVEL_CENSUS=<file>`; roadmap F5b item 3, spec
//! `specs/yang_f5b_stage1_one_cdt_per_face.md` §6 step 1b).
//!
//! For every curved face of an initial operand: the parameter rectangle its
//! Stage-1 mesh covers, the base partition of that rectangle (spans of at
//! most a quarter turn in an angular direction, one in a ruled one), and
//! the level [`uniform_subdivision_level`] reaches at the model-AABB d_ε
//! (`:391-395`) and at the bound the face is meshed to today — against the
//! triangles the face has today. No effect on any result.

use crate::param_surface::{uniform_subdivision_level, ParamRect};
use crate::{BRepEdge, BRepFace, BRepVertex, Surface};
use std::f64::consts::{FRAC_PI_2, TAU};

/// Levels past this are reported as `-1` (not reached), not searched.
const MAX_LEVEL: u32 = 9;
/// The census reads an angular extent off a ring of this many bins.
const BINS: usize = 4096;

/// The arc of the circle the intervals `[lo, hi]` (radians, `hi − lo < 2π`)
/// cover, as `(start, span)`: the complement of the widest uncovered run of
/// bins. A ring with no uncovered bin is the whole turn from 0.
fn covered_arc(intervals: &[(f64, f64)]) -> (f64, f64) {
    let mut covered = vec![false; BINS];
    let bin = |a: f64| ((a.rem_euclid(TAU) / TAU) * BINS as f64) as usize % BINS;
    for &(lo, hi) in intervals {
        let (b0, n) = (bin(lo), (((hi - lo) / TAU) * BINS as f64).ceil() as usize);
        for k in 0..=n.min(BINS - 1) {
            covered[(b0 + k) % BINS] = true;
        }
    }
    let (mut best_len, mut best_end) = (0usize, 0usize);
    let mut run = 0usize;
    for k in 0..2 * BINS {
        if covered[k % BINS] {
            run = 0;
        } else {
            run += 1;
            if run > best_len && run <= BINS {
                best_len = run;
                best_end = k % BINS;
            }
        }
    }
    if best_len == 0 {
        return (0.0, TAU);
    }
    let start = ((best_end + 1) % BINS) as f64 / BINS as f64 * TAU;
    (start, (BINS - best_len) as f64 / BINS as f64 * TAU)
}

pub(crate) fn maybe_log_stage1_level_census(
    verts: &[BRepVertex],
    edges: &[BRepEdge],
    faces: &[BRepFace],
    tess: &crate::stage1_tessellate::Stage1Tess,
) {
    let Some(path) = std::env::var_os("YANG_S1_LEVEL_CENSUS") else {
        return;
    };
    let case = std::env::var("ASSAY_CASE").unwrap_or_else(|_| "-".into());
    let d_bbox = crate::stage1_tessellate::brep_model_chord_bound(verts, edges, faces);
    let d_operand = crate::stage1_tessellate::curved_chord_bound(edges);
    let mut out = String::new();
    for (fi, f) in faces.iter().enumerate() {
        let kind = match f.surface {
            Surface::Plane { .. } => continue,
            Surface::Cylinder { .. } => "cylinder",
            Surface::Cone { .. } => "cone",
            Surface::Sphere { .. } => "sphere",
            Surface::Torus { .. } => "torus",
        };
        let Some(range) = tess.face_tri_ranges.get(fi).cloned() else {
            continue;
        };
        let tris = &tess.tris[range];
        if tris.is_empty() {
            continue;
        }
        let mut surface = f.surface;
        let (mut us, mut vs) = (Vec::new(), Vec::new());
        let (mut v_lo, mut v_hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for t in tris {
            let pts = t.map(|v| tess.verts[v as usize]);
            let (s, uv) = crate::stage1_tessellate::stage1_tri_surface_and_uv(f.surface, pts);
            surface = s;
            let (u0, u1) = uv.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| {
                (a.0.min(p.x()), a.1.max(p.x()))
            });
            let (w0, w1) = uv.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, p| {
                (a.0.min(p.y()), a.1.max(p.y()))
            });
            us.push((u0, u1));
            vs.push((w0, w1));
            v_lo = v_lo.min(w0);
            v_hi = v_hi.max(w1);
        }
        let (u0, span_u) = covered_arc(&us);
        let v_angular = matches!(surface, Surface::Torus { .. });
        let (v0, span_v) = if v_angular {
            covered_arc(&vs)
        } else {
            (v_lo, v_hi - v_lo)
        };
        let quarter = |span: f64| ((span / FRAC_PI_2) - 1e-9).ceil().max(1.0) as usize;
        let base = (
            quarter(span_u),
            match surface {
                Surface::Sphere { .. } | Surface::Torus { .. } => quarter(span_v),
                _ => 1,
            },
        );
        let rect = ParamRect {
            u0,
            u1: u0 + span_u,
            v0,
            v1: v0 + span_v,
        };
        let d_face = crate::stage4_correct::face_chord_bound(f, edges).or(d_operand);
        let level = |d: Option<f64>| -> (i64, i64) {
            let Some(d) = d.filter(|d| d.is_finite() && *d > 0.0) else {
                return (-2, -2);
            };
            match uniform_subdivision_level(&surface, rect, base, d, MAX_LEVEL) {
                Ok(Some(l)) => (
                    i64::from(l),
                    2 * ((base.0 << l) as i64) * ((base.1 << l) as i64),
                ),
                Ok(None) => (-1, -1),
                Err(_) => (-3, -3),
            }
        };
        let (l_bbox, t_bbox) = level(d_bbox);
        let (l_face, t_face) = level(d_face);
        out.push_str(&format!(
            "{case}\t{fi}\t{kind}\t{}\t{span_u:.4}\t{span_v:.6e}\t{}x{}\t{:.6e}\t{l_bbox}\t{t_bbox}\t{:.6e}\t{l_face}\t{t_face}\n",
            tris.len(),
            base.0,
            base.1,
            d_bbox.unwrap_or(f64::NAN),
            d_face.unwrap_or(f64::NAN),
        ));
    }
    if out.is_empty() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write;
        // One write for the operand: parallel assay jobs append to one file.
        let _ = file.write_all(out.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::covered_arc;
    use std::f64::consts::{PI, TAU};

    #[test]
    fn covered_arc_is_the_complement_of_the_widest_gap() {
        // Two arcs either side of the seam: the cover runs through 0.
        let (start, span) = covered_arc(&[(5.5, 6.2), (6.2, TAU + 0.4), (0.4, 1.0)]);
        assert!((start - 5.5).abs() < 2.0 * TAU / 4096.0, "{start}");
        assert!(
            (span - (TAU - 5.5 + 1.0)).abs() < 4.0 * TAU / 4096.0,
            "{span}"
        );
        // A whole turn has no gap.
        let turn: Vec<(f64, f64)> = (0..8)
            .map(|k| (f64::from(k) * PI / 4.0, f64::from(k + 1) * PI / 4.0))
            .collect();
        assert_eq!(covered_arc(&turn), (0.0, TAU));
    }
}
