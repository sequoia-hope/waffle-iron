//! Print-only census of each curved face's B-Rep loops against its Stage-1
//! mesh (`YANG_S1_FACE_LOOP_CENSUS=<file>`; roadmap F5b item 3, spec
//! `specs/yang_f5b_stage1_one_cdt_per_face.md` §6 step 1d).
//!
//! A face chart built from the B-Rep loops has to answer from the loops
//! alone what `stage4_patch_chart::domain_chart` reads off a patch's
//! triangles. This census measures what the loops say: whether, once the
//! edges a loop runs both ways (a seam) are taken out, the loops are the
//! mesh's boundary in the mesh's direction; how each loop winds the periods
//! of its surface and which way it turns in the parameter domain; and the
//! class the chart gives the face from its triangles. No effect on any
//! result.

use crate::param_surface::{AnalyticInverse, Degeneracy, ParamSurface, Uv};
use crate::stage1_tessellate::loop_polyline;
use crate::{BRepEdge, BRepFace, Surface};
use cad_primitives::Point3;
use std::collections::{BTreeMap, BTreeSet};

/// A loop walked on the universal cover of the domain: whole periods it
/// winds on each axis, twice its signed area there, and whether a vertex
/// sits on a degenerate iso-line. `None` when the inverse refuses a vertex.
fn walk_loop(surface: &Surface, verts: &[Point3], cyc: &[u32]) -> Option<((i64, i64), f64, bool)> {
    let dom = surface.domain();
    let deg: Vec<f64> = dom
        .degenerate
        .iter()
        .filter_map(|d| match *d {
            Degeneracy::VIso(v) => Some(v),
            Degeneracy::UIso(_) => None,
        })
        .collect();
    let mut pts: Vec<Uv> = Vec::with_capacity(cyc.len() + 1);
    let mut on_deg = false;
    for k in 0..=cyc.len() {
        let v = cyc[k % cyc.len()];
        let p = verts.get(v as usize)?.as_array();
        let q = surface.inverse(p, pts.last().copied()).ok()?;
        on_deg |= deg.contains(&q.y());
        pts.push(q);
    }
    let (first, last) = (pts[0], pts[cyc.len()]);
    let wind = |d: f64, period: Option<f64>| period.map_or(0, |p| (d / p).round() as i64);
    let w = (
        wind(last.x() - first.x(), dom.u.period),
        wind(last.y() - first.y(), dom.v.period),
    );
    let mut area2 = 0.0;
    for k in 0..cyc.len() {
        area2 += pts[k].x() * pts[k + 1].y() - pts[k + 1].x() * pts[k].y();
    }
    // Close an open walk (a winding loop) back to its start.
    area2 += last.x() * first.y() - first.x() * last.y();
    Some((w, area2, on_deg))
}

pub(crate) fn maybe_log_stage1_face_loop_census(
    edges: &[BRepEdge],
    faces: &[BRepFace],
    tess: &crate::stage1_tessellate::Stage1Tess,
) {
    let Some(path) = std::env::var_os("YANG_S1_FACE_LOOP_CENSUS") else {
        return;
    };
    let case = std::env::var("ASSAY_CASE").unwrap_or_else(|_| "-".into());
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
        // The loops as mesh-vertex cycles, in the B-Rep's order.
        let mut loops: Vec<Vec<u32>> = Vec::new();
        let mut loop_err = false;
        let mut walks_raw = String::new();
        for lp in std::iter::once(&f.outer_loop).chain(&f.inner_loops) {
            match loop_polyline(fi, lp, edges, &tess.chains) {
                Ok(c) => loops.push(c),
                Err(_) => loop_err = true,
            }
        }
        // A loop the polyline expansion refuses, as its edges: kind and
        // B-Rep end vertices.
        if loop_err {
            for lp in std::iter::once(&f.outer_loop).chain(&f.inner_loops) {
                walks_raw.push('[');
                for &e in lp {
                    let ed = &edges[e as usize];
                    let k = match ed.curve {
                        crate::Curve::LineSegment => 'L',
                        crate::Curve::Circle { .. } => 'C',
                        crate::Curve::Ellipse { .. } => 'E',
                        crate::Curve::Parabola { .. } => 'P',
                        crate::Curve::Hyperbola { .. } => 'H',
                        crate::Curve::SurfacePair { .. } => 'S',
                    };
                    walks_raw.push_str(&format!("{k}{e}({}>{}) ", ed.start, ed.end));
                }
                walks_raw.push(']');
            }
        }
        // Directed loop edges, less the ones a loop runs both ways.
        let mut count: BTreeMap<(u32, u32), i64> = BTreeMap::new();
        let mut n_loop_edges = 0usize;
        for c in &loops {
            for k in 0..c.len() {
                let (a, b) = (c[k], c[(k + 1) % c.len()]);
                if a == b {
                    continue;
                }
                n_loop_edges += 1;
                *count.entry((a, b)).or_default() += 1;
                *count.entry((b, a)).or_default() -= 1;
            }
        }
        let net: BTreeSet<(u32, u32)> = count
            .iter()
            .filter(|(_, &n)| n > 0)
            .map(|(&e, _)| e)
            .collect();
        let seam_edges = (n_loop_edges - net.len()) / 2;
        let mesh: BTreeSet<(u32, u32)> = crate::stage4_construct::directed_boundary(tris)
            .into_iter()
            .collect();
        let reversed: BTreeSet<(u32, u32)> = mesh.iter().map(|&(a, b)| (b, a)).collect();
        let agree = if loop_err {
            "loop_error"
        } else if net == mesh {
            "same"
        } else if net == reversed {
            "reversed"
        } else {
            "differs"
        };
        // Each loop on the cover.
        let mut walks = String::new();
        for c in &loops {
            match walk_loop(&f.surface, &tess.verts, c) {
                Some((w, a2, on_deg)) => walks.push_str(&format!(
                    "{}:{},{}:{}{};",
                    c.len(),
                    w.0,
                    w.1,
                    if a2 > 0.0 {
                        "+"
                    } else if a2 < 0.0 {
                        "-"
                    } else {
                        "0"
                    },
                    if on_deg { "d" } else { "" },
                )),
                None => walks.push_str("refused;"),
            }
        }
        // The mesh's boundary cycles, chained from its directed boundary.
        let mut next: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for &(a, b) in &mesh {
            next.entry(a).or_default().push(b);
        }
        let simple = next.values().all(|v| v.len() == 1);
        let mut cycles: Vec<Vec<u32>> = Vec::new();
        if simple {
            let mut seen: BTreeSet<u32> = BTreeSet::new();
            for &start in next.keys() {
                if seen.contains(&start) {
                    continue;
                }
                let mut cyc = vec![start];
                seen.insert(start);
                let mut at = next[&start][0];
                while at != start && seen.insert(at) {
                    cyc.push(at);
                    match next.get(&at) {
                        Some(n) => at = n[0],
                        None => break,
                    }
                }
                cycles.push(cyc);
            }
        }
        let from_tris = if !simple {
            None
        } else {
            Some(crate::stage4_patch_chart::domain_chart(
                &f.surface,
                &tess.verts,
                &cycles,
                tris,
                &BTreeSet::new(),
                None,
                false,
            ))
        };
        let class = match &from_tris {
            None => "pinched_boundary".to_string(),
            Some(Ok(c)) => format!("{:?}", c.class),
            Some(Err(e)) => format!("refused:{e:?}"),
        };
        // The same face charted from its loops alone: the B-Rep's loops
        // where they are the mesh's boundary, the mesh's boundary cycles
        // where a loop carries a seam.
        let from_loops = match &from_tris {
            Some(Ok(t)) => {
                let on_cycle: BTreeSet<u32> = cycles.iter().flatten().copied().collect();
                let apex: Vec<u32> = tris
                    .iter()
                    .flatten()
                    .copied()
                    .filter(|v| !on_cycle.contains(v))
                    .collect::<BTreeSet<u32>>()
                    .into_iter()
                    .collect();
                let trim = if agree == "same" { &loops } else { &cycles };
                let budget = if t.budget.is_finite() && t.budget > 0.0 {
                    t.budget
                } else {
                    1.0
                };
                match crate::stage4_patch_chart::face_chart(
                    &f.surface,
                    &tess.verts,
                    trim,
                    f.reversed,
                    crate::stage4_patch_chart::FaceInside {
                        apex: &apex,
                        ..Default::default()
                    },
                    budget,
                ) {
                    Ok(l) => {
                        let shape = |c: &crate::stage4_patch_chart::DomainChart| {
                            let ring = |lp: &Vec<u32>| -> f64 {
                                let n = lp.len();
                                (0..n)
                                    .map(|i| {
                                        let (p, q) = (
                                            c.polygon.verts[lp[i] as usize],
                                            c.polygon.verts[lp[(i + 1) % n] as usize],
                                        );
                                        p.x() * q.y() - q.x() * p.y()
                                    })
                                    .sum()
                            };
                            let mut holes: Vec<f64> = c.polygon.holes.iter().map(ring).collect();
                            holes.sort_by(f64::total_cmp);
                            (
                                c.polygon.boundary.len(),
                                ring(&c.polygon.boundary),
                                holes,
                                c.new_verts.len(),
                            )
                        };
                        let (a, b) = (shape(t), shape(&l));
                        let close = |x: f64, y: f64| (x - y).abs() <= 1e-9 * (1.0 + x.abs());
                        if l.class != t.class {
                            format!("class:{:?}", l.class)
                        } else if a.0 != b.0 || a.2.len() != b.2.len() || a.3 != b.3 {
                            format!(
                                "shape:{}/{}:{}/{}:{}/{}",
                                a.0,
                                b.0,
                                a.2.len(),
                                b.2.len(),
                                a.3,
                                b.3
                            )
                        } else if !close(a.1, b.1)
                            || a.2.iter().zip(&b.2).any(|(&x, &y)| !close(x, y))
                        {
                            format!("area:{:.6e}/{:.6e}", a.1, b.1)
                        } else {
                            // The areas hold wherever a hole is drawn: a
                            // hole is the face's only where the outer loop
                            // encloses it.
                            let out = l
                                .polygon
                                .holes
                                .iter()
                                .flatten()
                                .filter(|&&i| {
                                    !crate::stage4_project::point_in_polygon(
                                        l.polygon.verts[i as usize],
                                        &l.polygon.boundary,
                                        &l.polygon.verts,
                                    )
                                })
                                .count();
                            if out > 0 {
                                format!("hole_out:{out}")
                            } else {
                                "eq".to_string()
                            }
                        }
                    }
                    Err(e) => format!("refused:{e:?}"),
                }
            }
            _ => "-".to_string(),
        };
        out.push_str(&format!(
            "{case}\t{fi}\t{kind}\t{}\t{}\t{}\t{seam_edges}\t{agree}\t{}\t{class}\t{walks}{walks_raw}\t{from_loops}\n",
            if f.reversed { "rev" } else { "fwd" },
            tris.len(),
            loops.len(),
            cycles.len(),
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
