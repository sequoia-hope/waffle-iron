//! The §4.4.1 update of a Stage-0 overlay region (N86).
//!
//! The §4.5.5 overlay triangulates its regions on the chord positions of the
//! rims; the rim vertices are then placed on their curves, and a triangle
//! that a placed vertex folded is the paper's "invalid discretization" of a
//! trimmed mesh, answered "through CDT" in the parameter domain
//! (`refs/text/yang2025_hybrid_boolean.txt:552-561`). A region of one class
//! is the trimmed patch, its class-boundary and domain-boundary edges are
//! its boundary curves, and the update is the one Stage 4 runs
//! ([`crate::stage4_construct::rebuild_patch_domain`]) on the pair's plane.

use std::collections::{BTreeMap, BTreeSet};

use cad_primitives::{Point3, Vector3};
use cherchi_rs::Mesh;

use super::{gate_tri_area, gate_tri_degenerate, gate_tri_valid_ex, ExactPos, Frame};
use crate::coplanar_overlay::RegionClass;
use crate::geom::Surface;
use crate::stage4_construct::{rebuild_patch_domain, ConstructError};
use crate::stage4_splice::SplicePatch;

/// Why a folded region kept its triangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegionRefusal {
    /// The boundary reaches one vertex, or one position, in two places.
    Pinch,
    /// The boundary edges do not close into cycles of three points or more.
    Open,
    /// The chart refused the region.
    Chart,
    /// The CDT refused the boundary (crossing or coincident constraints).
    Cdt,
    /// Another refusal of the rebuild.
    Rebuild,
    /// The rebuild dropped a vertex, added one, or changed the triangle
    /// count: the overlay's tables are indexed by triangle and by vertex.
    Shape,
    /// A new triangle fails the overlay's validity gate.
    Invalid,
}

impl RegionRefusal {
    pub(crate) fn tag(self) -> &'static str {
        match self {
            RegionRefusal::Pinch => "s0_region_refused_pinch",
            RegionRefusal::Open => "s0_region_refused_open",
            RegionRefusal::Chart => "s0_region_refused_chart",
            RegionRefusal::Cdt => "s0_region_refused_cdt",
            RegionRefusal::Rebuild => "s0_region_refused_rebuild",
            RegionRefusal::Shape => "s0_region_refused_shape",
            RegionRefusal::Invalid => "s0_region_refused_invalid",
        }
    }
}

/// What one call did: the regions rebuilt, and each refusal.
#[derive(Debug, Default)]
pub(crate) struct RegionUpdate {
    pub(crate) rebuilt: usize,
    pub(crate) refused: Vec<RegionRefusal>,
}

fn edge_key(a: u32, b: u32) -> [u32; 2] {
    if a < b {
        [a, b]
    } else {
        [b, a]
    }
}

/// Rebuild every region of one class that holds a folded triangle with a
/// placed vertex, each by the §4.4.1 update on the pair's plane. A region the
/// update refuses, or whose new triangles fail the overlay's validity gate,
/// keeps its triangles.
pub(crate) fn update_folded_regions(
    tris: &mut [[u32; 3]],
    class: &[RegionClass],
    edge_map: &mut BTreeMap<[u32; 2], Vec<usize>>,
    coords: &[Point3],
    frame: &Frame,
    ex: &ExactPos,
    minted: &[bool],
) -> RegionUpdate {
    let mut out = RegionUpdate::default();
    let folded: Vec<usize> = (0..tris.len())
        .filter(|&ti| {
            let t = &tris[ti];
            !gate_tri_degenerate(t, coords)
                && gate_tri_area(t, coords, frame) <= 0.0
                && t.iter()
                    .any(|&v| minted.get(v as usize).copied().unwrap_or(false))
        })
        .collect();
    if folded.is_empty() {
        return out;
    }

    // Regions: triangles joined across an edge two triangles of one class
    // share. Every other edge is a boundary of its region.
    let mut parent: Vec<usize> = (0..tris.len()).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for inc in edge_map.values() {
        if let [i, j] = inc[..] {
            if class[i] == class[j] {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                if a != b {
                    // The lower index is the root: a region is named by its
                    // lowest triangle.
                    let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                    parent[hi] = lo;
                }
            }
        }
    }
    let roots: BTreeSet<usize> = folded.iter().map(|&ti| find(&mut parent, ti)).collect();
    let mut members: BTreeMap<usize, Vec<u32>> = roots.iter().map(|&r| (r, Vec::new())).collect();
    for ti in 0..tris.len() {
        let r = find(&mut parent, ti);
        if let Some(m) = members.get_mut(&r) {
            m.push(ti as u32);
        }
    }

    let n = frame.n;
    let surface = Surface::Plane {
        normal: Vector3::new(n[0], n[1], n[2]),
        d: frame.d,
    };
    for region in members.into_values() {
        match rebuild_region(tris, &region, &surface, edge_map, coords, frame, ex) {
            Ok(new_tris) => {
                for (&ti, old) in region.iter().zip(region.iter().map(|&t| tris[t as usize])) {
                    for k in 0..3 {
                        let key = edge_key(old[k], old[(k + 1) % 3]);
                        if let Some(v) = edge_map.get_mut(&key) {
                            v.retain(|&x| x != ti as usize);
                            if v.is_empty() {
                                edge_map.remove(&key);
                            }
                        }
                    }
                }
                for (&ti, &t) in region.iter().zip(&new_tris) {
                    tris[ti as usize] = t;
                    for k in 0..3 {
                        edge_map
                            .entry(edge_key(t[k], t[(k + 1) % 3]))
                            .or_default()
                            .push(ti as usize);
                    }
                }
                out.rebuilt += 1;
            }
            Err(why) => out.refused.push(why),
        }
    }
    out
}

/// The §4.4.1 update of one region: its boundary cycles, the rebuild on the
/// plane, and the overlay's validity gate on every new triangle.
///
/// Vertices the overlay merged keep their indices and share one position
/// (Fig. 11(b) to (c): the merged point is one point). A run of them along
/// the boundary is one point of the polygon the CDT reads; the triangles of
/// no area between them are written back as a fan from the next boundary
/// vertex, so every index stays on the boundary it was on.
fn rebuild_region(
    tris: &[[u32; 3]],
    region: &[u32],
    surface: &Surface,
    edge_map: &BTreeMap<[u32; 2], Vec<usize>>,
    coords: &[Point3],
    frame: &Frame,
    ex: &ExactPos,
) -> Result<Vec<[u32; 3]>, RegionRefusal> {
    let inside: BTreeSet<usize> = region.iter().map(|&t| t as usize).collect();
    // Directed boundary: an edge of a region triangle whose other side is
    // not a triangle of the region.
    let mut next: BTreeMap<u32, u32> = BTreeMap::new();
    for &ti in region {
        let t = tris[ti as usize];
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let interior = edge_map
                .get(&edge_key(a, b))
                .is_some_and(|inc| inc.len() == 2 && inc.iter().all(|x| inside.contains(x)));
            if !interior && next.insert(a, b).is_some() {
                return Err(RegionRefusal::Pinch);
            }
        }
    }
    let mut cycles: Vec<Vec<u32>> = Vec::new();
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    for &start in next.keys() {
        if seen.contains(&start) {
            continue;
        }
        let mut cyc = vec![start];
        seen.insert(start);
        let mut at = start;
        loop {
            let Some(&to) = next.get(&at) else {
                return Err(RegionRefusal::Open);
            };
            if to == start {
                break;
            }
            if !seen.insert(to) {
                return Err(RegionRefusal::Open);
            }
            cyc.push(to);
            at = to;
        }
        cycles.push(cyc);
    }
    if cycles.is_empty() {
        return Err(RegionRefusal::Open);
    }

    // Runs of one position along each cycle. `first` maps every vertex of a
    // run to the run's first vertex; `runs` holds each run of two or more
    // with the first vertex of the run after it.
    let bits = |v: u32| {
        let p = coords[v as usize];
        [p.x().to_bits(), p.y().to_bits(), p.z().to_bits()]
    };
    let mut first: BTreeMap<u32, u32> = BTreeMap::new();
    let mut runs: Vec<(Vec<u32>, u32)> = Vec::new();
    let mut points: Vec<Vec<u32>> = Vec::with_capacity(cycles.len());
    for cyc in &cycles {
        let n = cyc.len();
        // Start where a run starts.
        let Some(s0) = (0..n).find(|&i| bits(cyc[i]) != bits(cyc[(i + n - 1) % n])) else {
            return Err(RegionRefusal::Open);
        };
        let mut cyc_points: Vec<u32> = Vec::new();
        let mut cyc_runs: Vec<Vec<u32>> = Vec::new();
        for k in 0..n {
            let v = cyc[(s0 + k) % n];
            match cyc_runs.last_mut() {
                Some(run) if bits(run[0]) == bits(v) => run.push(v),
                _ => {
                    cyc_points.push(v);
                    cyc_runs.push(vec![v]);
                }
            }
        }
        if cyc_points.len() < 3 {
            return Err(RegionRefusal::Open);
        }
        for (i, run) in cyc_runs.iter().enumerate() {
            for &v in run {
                first.insert(v, run[0]);
            }
            if run.len() > 1 {
                runs.push((run.clone(), cyc_points[(i + 1) % cyc_points.len()]));
            }
        }
        points.push(cyc_points);
    }
    // One position, one point: a position the boundary reaches in two runs,
    // or that an interior vertex shares, is not this reading's.
    let mut at_position: BTreeSet<[u64; 3]> = BTreeSet::new();
    for &v in points.iter().flatten() {
        if !at_position.insert(bits(v)) {
            return Err(RegionRefusal::Pinch);
        }
    }
    let mut live: Vec<[u32; 3]> = Vec::with_capacity(region.len());
    for &ti in region {
        let t = tris[ti as usize];
        if gate_tri_degenerate(&t, coords) {
            continue;
        }
        let mut m = t;
        for v in m.iter_mut() {
            match first.get(v) {
                Some(&f) => *v = f,
                None if at_position.contains(&bits(*v)) => return Err(RegionRefusal::Pinch),
                None => {}
            }
        }
        live.push(m);
    }

    let patch = SplicePatch {
        cycles: points,
        tris: (0..live.len() as u32).collect(),
        surface: *surface,
    };
    let mesh = Mesh {
        verts: coords.to_vec(),
        tris: live,
    };
    let plan =
        rebuild_patch_domain(&mesh, 0, &patch, None, &BTreeSet::new()).map_err(|e| match e {
            ConstructError::DomainChart { .. } => RegionRefusal::Chart,
            ConstructError::Cdt { .. } => RegionRefusal::Cdt,
            _ => RegionRefusal::Rebuild,
        })?;
    if !plan.new_verts.is_empty() || !plan.dropped.is_empty() {
        return Err(RegionRefusal::Shape);
    }
    let mut new_tris = plan.new_tris;
    for (run, after) in &runs {
        for w in run.windows(2) {
            new_tris.push([w[0], w[1], *after]);
        }
    }
    if new_tris.len() != region.len() {
        return Err(RegionRefusal::Shape);
    }
    if !new_tris
        .iter()
        .all(|t| gate_tri_valid_ex(t, coords, frame, ex))
    {
        return Err(RegionRefusal::Invalid);
    }
    Ok(new_tris)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage0::gate_tri_valid;
    use crate::stage4_construct::directed_boundary;

    fn frame_z0() -> Frame {
        Frame {
            n: [0.0, 0.0, 1.0],
            d: 0.0,
            o: [0.0, 0.0, 0.0],
            e1: [1.0, 0.0, 0.0],
            e2: [0.0, 1.0, 0.0],
        }
    }

    fn p(u: f64, v: f64) -> Point3 {
        Point3::new(u, v, 0.0)
    }

    fn edge_map_of(tris: &[[u32; 3]]) -> BTreeMap<[u32; 2], Vec<usize>> {
        let mut m: BTreeMap<[u32; 2], Vec<usize>> = BTreeMap::new();
        for (ti, t) in tris.iter().enumerate() {
            for k in 0..3 {
                m.entry(edge_key(t[k], t[(k + 1) % 3]))
                    .or_default()
                    .push(ti);
            }
        }
        m
    }

    fn canon(m: &BTreeMap<[u32; 2], Vec<usize>>) -> BTreeMap<[u32; 2], Vec<usize>> {
        m.iter()
            .map(|(k, v)| {
                let mut v = v.clone();
                v.sort_unstable();
                (*k, v)
            })
            .collect()
    }

    fn area_sum(tris: &[[u32; 3]], coords: &[Point3], frame: &Frame) -> f64 {
        tris.iter()
            .map(|t| gate_tri_area(t, coords, frame) / 2.0)
            .sum()
    }

    /// An A-only region 1 → 0 → 2 → 4 → 3 (a 4 × 2 rectangle with vertex 0
    /// on its bottom side) and an Overlap triangle across the edge (2, 4).
    /// The triangles were drawn with vertex 0 below the side, at (2, −0.5);
    /// placed at (2, 0.5) it folds the triangle (1, 0, 2) and leaves the
    /// boundary simple.
    fn region(at: (f64, f64)) -> (Vec<[u32; 3]>, Vec<RegionClass>, Vec<Point3>, Vec<bool>) {
        let tris = vec![[1, 0, 2], [1, 2, 4], [1, 4, 3], [2, 5, 4]];
        let mut class = vec![RegionClass::AOnly; 3];
        class.push(RegionClass::Overlap);
        let coords = vec![
            p(at.0, at.1),
            p(0.0, 0.0),
            p(4.0, 0.0),
            p(0.0, 2.0),
            p(4.0, 2.0),
            p(6.0, 1.0),
        ];
        let mut minted = vec![false; coords.len()];
        minted[0] = true;
        (tris, class, coords, minted)
    }

    /// §4.4.1 (`refs/text/yang2025_hybrid_boolean.txt:552-561`): a region a
    /// placed boundary vertex folded is triangulated again from its
    /// boundary — the same boundary, the same area, no folded triangle —
    /// and the region across a class boundary is not touched.
    #[test]
    fn a_folded_region_is_rebuilt_from_its_boundary() {
        let (mut tris, class, coords, minted) = region((2.0, 0.5));
        let frame = frame_z0();
        assert!(
            !gate_tri_valid(&[1, 0, 2], &coords, &frame),
            "the fixture starts folded"
        );
        let before = tris.clone();
        let mut em = edge_map_of(&tris);
        let done = update_folded_regions(
            &mut tris,
            &class,
            &mut em,
            &coords,
            &frame,
            &ExactPos::NONE,
            &minted,
        );
        assert_eq!((done.rebuilt, done.refused.len()), (1, 0), "{done:?}");
        for t in &tris {
            assert!(gate_tri_valid(t, &coords, &frame), "{t:?} is folded");
        }
        assert_eq!(
            tris[3], before[3],
            "the Overlap triangle is not the region's"
        );
        assert_eq!(
            directed_boundary(&tris[..3]),
            directed_boundary(&before[..3]),
            "the region keeps its boundary"
        );
        // The rectangle less the notch under vertex 0: 8 − 1.
        let total = area_sum(&tris[..3], &coords, &frame);
        assert!((total - 7.0).abs() < 1e-12, "cover area {total}");
        assert_eq!(canon(&em), canon(&edge_map_of(&tris)));
    }

    /// Fig. 11(b) to (c): two vertices the overlay merged share one position
    /// and are one point of the polygon. The CDT reads the point once; both
    /// indices stay on the boundary, joined by a triangle of no area.
    #[test]
    fn merged_vertices_are_one_point_of_the_polygon() {
        let (_, _, mut coords, _) = region((2.0, 0.5));
        // Vertex 6 is merged onto vertex 0: the boundary runs 1 → 0 → 6 → 2.
        coords.push(coords[0]);
        let mut tris = vec![[1, 0, 2], [0, 6, 2], [1, 2, 4], [1, 4, 3]];
        let class = vec![RegionClass::AOnly; 4];
        let mut minted = vec![false; coords.len()];
        minted[0] = true;
        minted[6] = true;
        let frame = frame_z0();
        assert!(!gate_tri_valid(&[1, 0, 2], &coords, &frame));
        let before = tris.clone();
        let mut em = edge_map_of(&tris);
        let done = update_folded_regions(
            &mut tris,
            &class,
            &mut em,
            &coords,
            &frame,
            &ExactPos::NONE,
            &minted,
        );
        assert_eq!((done.rebuilt, done.refused.len()), (1, 0), "{done:?}");
        assert_eq!(tris.len(), before.len());
        let flat: Vec<&[u32; 3]> = tris
            .iter()
            .filter(|t| gate_tri_degenerate(t, &coords))
            .collect();
        assert_eq!(flat.len(), 1, "one triangle of no area joins the pair");
        assert!(flat[0].contains(&0) && flat[0].contains(&6));
        for t in &tris {
            assert!(gate_tri_valid(t, &coords, &frame), "{t:?} is folded");
        }
        assert_eq!(directed_boundary(&tris), directed_boundary(&before));
        let total = area_sum(&tris, &coords, &frame);
        assert!((total - 7.0).abs() < 1e-12, "cover area {total}");
        assert_eq!(canon(&em), canon(&edge_map_of(&tris)));
    }

    /// A placed vertex that carries the boundary across itself changes the
    /// region, which is not a re-triangulation: at (2, 2.5) the edge 1 → 0
    /// crosses the edge 4 → 3. The update refuses and nothing is changed.
    #[test]
    fn a_boundary_that_crosses_itself_is_refused_and_kept() {
        let (mut tris, class, coords, minted) = region((2.0, 2.5));
        let frame = frame_z0();
        assert!(!gate_tri_valid(&[1, 0, 2], &coords, &frame));
        let before = tris.clone();
        let mut em = edge_map_of(&tris);
        let em_before = canon(&em);
        let done = update_folded_regions(
            &mut tris,
            &class,
            &mut em,
            &coords,
            &frame,
            &ExactPos::NONE,
            &minted,
        );
        assert_eq!(done.rebuilt, 0, "{done:?}");
        assert_eq!(done.refused, vec![RegionRefusal::Cdt]);
        assert_eq!(tris, before);
        assert_eq!(canon(&em), em_before);
    }

    /// The §4.4.1 update removes an interior vertex of a plane patch (it
    /// carries no d(T)). The overlay's tables are indexed by triangle and by
    /// vertex, so a rebuild that would drop one is refused and the region
    /// keeps its triangles.
    #[test]
    fn a_rebuild_that_drops_an_interior_vertex_is_refused_and_kept() {
        // 1 → 0 → 2 → 4 with the interior vertex 3; vertex 0 placed across
        // the line of (3, 1).
        let mut tris = vec![[0, 2, 3], [0, 3, 1], [1, 3, 4], [3, 2, 4]];
        let class = vec![RegionClass::AOnly; 4];
        let coords = vec![
            p(0.8, 0.4),
            p(0.0, 0.0),
            p(4.0, 0.0),
            p(2.0, 0.6),
            p(2.0, 2.0),
        ];
        let minted = vec![true, false, false, false, false];
        let frame = frame_z0();
        assert!(!gate_tri_valid(&[0, 3, 1], &coords, &frame));
        let before = tris.clone();
        let mut em = edge_map_of(&tris);
        let done = update_folded_regions(
            &mut tris,
            &class,
            &mut em,
            &coords,
            &frame,
            &ExactPos::NONE,
            &minted,
        );
        assert_eq!(done.rebuilt, 0, "{done:?}");
        assert_eq!(done.refused, vec![RegionRefusal::Shape]);
        assert_eq!(tris, before);
    }

    /// No folded triangle with a placed vertex: nothing is read or changed.
    #[test]
    fn a_region_with_no_fold_is_left_alone() {
        let (mut tris, class, coords, minted) = region((2.0, -0.5));
        let frame = frame_z0();
        assert!(tris.iter().all(|t| gate_tri_valid(t, &coords, &frame)));
        let before = tris.clone();
        let mut em = edge_map_of(&tris);
        let done = update_folded_regions(
            &mut tris,
            &class,
            &mut em,
            &coords,
            &frame,
            &ExactPos::NONE,
            &minted,
        );
        assert_eq!((done.rebuilt, done.refused.len()), (0, 0));
        assert_eq!(tris, before);
    }
}
