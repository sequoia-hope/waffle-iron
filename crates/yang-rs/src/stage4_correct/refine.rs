#[allow(clippy::wildcard_imports)]
use super::*;

/// Yang §4.3.4 (`refs/text/yang2025_hybrid_boolean.txt:575-593`): "for two
/// consecutive points p and q on the optimized intersection line … the
/// optimization results in an intersection m between p and q", and while
/// `h < d_p·10²`, `l < d_p·10³`, `α < π/18` do not all hold, "we continue
/// to insert midpoints between pm and mq".
///
/// Every mesh edge that carries a typed closed-form conic
/// ([`super::reversal::curve_chains`]) is such a pair. Its midpoints are
/// taken at the conic's parameter midpoint
/// ([`crate::stage4_construct::refine_conic_chain`]) and inserted into the
/// mesh by splitting the edge: each triangle on the edge becomes a fan from
/// its opposite vertex. The §4.4.1 update that follows re-triangulates the
/// patches the edge bounds against the refined curve; a patch it leaves
/// keeps the fan.
///
/// The paper puts no limit on the points of an edge and neither does this:
/// `l < d_p·10³` halves with every level, so the recursion ends.
///
/// Not refined, and counted in `YANG_REPAIR_CENSUS`: an edge on a curve
/// with no periodic parameter (parabola, hyperbola, a degree-4 curve —
/// `s434_refine_curve_not_periodic`), and an edge of a circle or an ellipse
/// whose points have no parameter on it (`s434_refine_edge_declined`).
///
/// A fan triangle takes its parent's attribution, side label and `d(T)`.
/// Returns each vertex inserted with its parameter on the curve
/// ([`super::reversal::conic_param`]): an intersection point like the
/// relocated ones, recorded the way they are.
#[allow(clippy::too_many_arguments)]
pub(crate) fn refine_intersection_curves(
    mesh: &mut Mesh,
    attribution: &mut Vec<Option<TriangleAttribution>>,
    side_labels: &mut Vec<TriangleSideLabel>,
    tri_bounds: &mut Vec<f64>,
    a: &BRep,
    b: &BRep,
    full_arrangement: bool,
    vertex_params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> Result<Vec<(u32, f64)>, YangError> {
    use std::collections::BTreeMap;
    let map = TriangleAttributionMap {
        attributions: std::mem::take(attribution),
    };
    let sl_map = TriangleSideLabelMap {
        labels: if full_arrangement {
            std::mem::take(side_labels)
        } else {
            Vec::new()
        },
    };
    let read = super::reversal::curve_chains(mesh, &map, full_arrangement.then_some(&sl_map), a, b);
    *attribution = map.attributions;
    if full_arrangement {
        *side_labels = sl_map.labels;
    }
    let curves = read?.curves;

    // Per edge `(lo, hi)`: the inserted vertices in order from `lo` to `hi`.
    let mut inserts: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    let mut points: Vec<Point3> = Vec::new();
    let mut params: Vec<f64> = Vec::new();
    let first_new = u32::try_from(mesh.verts.len()).expect("mesh vertex count fits u32");
    let (mut not_periodic, mut declined, mut most) = (0usize, 0usize, 0usize);
    for (&(lo, hi), curve) in &curves {
        if matches!(curve, Curve::LineSegment) {
            continue;
        }
        if !super::reversal::conic_param_periodic(curve) {
            not_periodic += 1;
            continue;
        }
        let base = first_new + u32::try_from(points.len()).expect("insert count fits u32");
        let Some((pts, refined)) = crate::stage4_construct::refine_conic_chain(
            &mesh.verts,
            &[lo, hi],
            curve,
            base,
            u64::MAX,
        ) else {
            declined += 1;
            continue;
        };
        if pts.is_empty() {
            continue;
        }
        let Some(ts) = pts
            .iter()
            .map(|&p| super::reversal::conic_param(curve, p))
            .collect::<Option<Vec<f64>>>()
        else {
            declined += 1;
            continue;
        };
        most = most.max(pts.len());
        params.extend(ts);
        inserts.insert((lo, hi), refined[1..refined.len() - 1].to_vec());
        points.extend_from_slice(&pts);
    }
    crate::repair_census::log("s434_refine_curve_not_periodic", not_periodic);
    crate::repair_census::log("s434_refine_edge_declined", declined);
    crate::repair_census::log("s434_refine_edge_most_points", most);
    if inserts.is_empty() {
        return Ok(Vec::new());
    }
    let new_verts: Vec<(u32, f64)> = (first_new..).zip(params).collect();
    mesh.verts.extend_from_slice(&points);
    if let Some(vp) = vertex_params {
        vp.push_bare(points.len());
    }

    let has_labels = side_labels.len() == mesh.tris.len();
    let old_tris = std::mem::take(&mut mesh.tris);
    let old_attr = std::mem::take(attribution);
    let old_labels = std::mem::take(side_labels);
    let old_bounds = std::mem::take(tri_bounds);
    for (t, tri) in old_tris.iter().enumerate() {
        let mut parts: Vec<[u32; 3]> = Vec::new();
        split_triangle(*tri, &inserts, &mut parts);
        for part in parts {
            mesh.tris.push(part);
            attribution.push(old_attr[t]);
            if has_labels {
                side_labels.push(old_labels[t]);
            }
            tri_bounds.push(old_bounds[t]);
        }
    }
    if !has_labels {
        *side_labels = old_labels;
    }
    Ok(new_verts)
}

/// `tri` with every edge that has inserted vertices split: a fan from the
/// vertex opposite the first such edge, and each fan triangle split again
/// on the edges of `tri` it still holds whole. The winding is `tri`'s.
fn split_triangle(
    tri: [u32; 3],
    inserts: &std::collections::BTreeMap<(u32, u32), Vec<u32>>,
    out: &mut Vec<[u32; 3]>,
) {
    for k in 0..3 {
        let (s, e, c) = (tri[k], tri[(k + 1) % 3], tri[(k + 2) % 3]);
        let key = if s < e { (s, e) } else { (e, s) };
        let Some(mid) = inserts.get(&key) else {
            continue;
        };
        // The edge's vertices from `s` to `e`.
        let mut run: Vec<u32> = Vec::with_capacity(mid.len() + 2);
        run.push(s);
        if s < e {
            run.extend(mid.iter().copied());
        } else {
            run.extend(mid.iter().rev().copied());
        }
        run.push(e);
        for w in run.windows(2) {
            split_triangle([w[0], w[1], c], inserts, out);
        }
        return;
    }
    out.push(tri);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inserts_of(
        entries: &[((u32, u32), &[u32])],
    ) -> std::collections::BTreeMap<(u32, u32), Vec<u32>> {
        entries.iter().map(|&(k, v)| (k, v.to_vec())).collect()
    }

    #[test]
    fn a_triangle_off_every_refined_edge_is_kept() {
        let ins = inserts_of(&[((0, 1), &[9])]);
        let mut out = Vec::new();
        split_triangle([1, 2, 3], &ins, &mut out);
        assert_eq!(out, vec![[1, 2, 3]]);
    }

    #[test]
    fn one_refined_edge_becomes_a_fan_in_the_triangles_winding() {
        // Edge (2, 5) holds 10, 11 from 2 to 5; the triangle runs 5 → 2.
        let ins = inserts_of(&[((2, 5), &[10, 11])]);
        let mut out = Vec::new();
        split_triangle([5, 2, 7], &ins, &mut out);
        assert_eq!(out, vec![[5, 11, 7], [11, 10, 7], [10, 2, 7]]);
        // And its neighbour across the edge, running 2 → 5.
        let mut out = Vec::new();
        split_triangle([8, 2, 5], &ins, &mut out);
        assert_eq!(out, vec![[2, 10, 8], [10, 11, 8], [11, 5, 8]]);
    }

    #[test]
    fn two_refined_edges_of_one_triangle_are_both_split() {
        let ins = inserts_of(&[((0, 1), &[10]), ((1, 2), &[11])]);
        let mut out = Vec::new();
        split_triangle([0, 1, 2], &ins, &mut out);
        // Fan from 2 over (0, 10, 1); the part that keeps (1, 2) is split
        // again from 10.
        assert_eq!(out, vec![[0, 10, 2], [1, 11, 10], [11, 2, 10]]);
        // Every directed edge of the parts either cancels inside or is on
        // the boundary 0 → 10 → 1 → 11 → 2 → 0.
        let mut net: std::collections::BTreeMap<(u32, u32), i32> =
            std::collections::BTreeMap::new();
        for t in &out {
            for k in 0..3 {
                let (s, e) = (t[k], t[(k + 1) % 3]);
                *net.entry((s.min(e), s.max(e))).or_default() += if s < e { 1 } else { -1 };
            }
        }
        let boundary: Vec<(u32, u32)> = net
            .iter()
            .filter(|&(_, &n)| n != 0)
            .map(|(&k, _)| k)
            .collect();
        assert_eq!(boundary, vec![(0, 2), (0, 10), (1, 10), (1, 11), (2, 11)]);
    }
}
