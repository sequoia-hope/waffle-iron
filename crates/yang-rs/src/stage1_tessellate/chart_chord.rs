//! The bound a cylinder or cone chart face is meshed to (Yang §4.1.1: "until
//! reaching the given distance tolerance d_ε"), and a census of a cylinder
//! mesh's edges against a sagitta bound.
//!
//! For a flat triangle on a cylinder of radius `r` the worst radial deficit
//! is at the midpoint of its widest-azimuth edge, `r·(1 − cos(Δθ/2))`. The
//! face's grid meets its bound by Theorem A.2 (`face_mesh`); the census is
//! the tests' independent reading of the mesh that came out (R0026: a
//! boundary-only triangulation fanned a rim vertex across 39°–41° against a
//! 32.7° rim step, 1.50 × d_ε).

/// Wrapped azimuth difference `|θ_b − θ_a|` in `[0, π]`.
#[cfg(test)]
pub(crate) fn azimuth_span(a: f64, b: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    let d = (b - a).rem_euclid(two_pi);
    d.min(two_pi - d)
}

/// Radial deficit at the midpoint of a flat chord spanning `dtheta` of
/// azimuth on a cylinder of radius `radius`.
#[cfg(test)]
pub(crate) fn cylinder_chord_sag(radius: f64, dtheta: f64) -> f64 {
    radius * (1.0 - (0.5 * dtheta).cos())
}

/// What a cylinder chart's domain grid is derived from.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ChartBudget {
    /// The operand's chord budget as Stage 3/4 read it back
    /// (`curved_chord_bound`, else `ellipse_rim_chord_bound`).
    pub(crate) budget: Option<f64>,
    /// A per-face demand from the self-contact guard (`face_chord_demands`):
    /// a skin thinner than the surface's own chord sag. Never looser.
    pub(crate) demand: Option<f64>,
}

impl ChartBudget {
    /// The face's own d_ε: the operand's bound, or the tighter demand the
    /// face carries (a §4.5.2 refinement, a thin skin).
    pub(crate) fn d_eps(&self) -> Option<f64> {
        let pos = |x: Option<f64>| x.filter(|v| v.is_finite() && *v > 0.0);
        match (pos(self.budget), pos(self.demand)) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (Some(x), None) | (None, Some(x)) => Some(x),
            (None, None) => None,
        }
    }
}

/// Census of a cylinder chart triangulation's edges against a sagitta bound.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ChartSagCensus {
    pub(crate) n_interior: usize,
    pub(crate) n_boundary: usize,
    /// Interior (CDT-chosen) edges whose chord sagitta exceeds the bound.
    pub(crate) interior_violations: usize,
    /// Worst interior `sag / bound` (0 when there is no interior edge).
    pub(crate) interior_max_ratio: f64,
    /// Worst boundary-chord `sag / bound` (measured, never enforced here).
    pub(crate) boundary_max_ratio: f64,
}

/// Walk every undirected edge of `tris` once; `theta_of` gives a vertex's
/// azimuth about the cylinder axis, `is_boundary_chord` says whether the edge
/// is a boundary chord (governed by its own sampling contract) rather than an
/// interior diagonal the CDT chose. Violation = `sag > bound·(1 + 1e-9)`.
#[cfg(test)]
pub(crate) fn chart_sag_census(
    tris: &[[u32; 3]],
    radius: f64,
    bound: f64,
    theta_of: impl Fn(u32) -> f64,
    is_boundary_chord: impl Fn(u32, u32) -> bool,
) -> ChartSagCensus {
    let mut seen: std::collections::BTreeSet<(u32, u32)> = std::collections::BTreeSet::new();
    let mut c = ChartSagCensus::default();
    let tol = bound * (1.0 + 1e-9);
    for t in tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let key = (a.min(b), a.max(b));
            if !seen.insert(key) {
                continue;
            }
            let sag = cylinder_chord_sag(radius, azimuth_span(theta_of(a), theta_of(b)));
            let ratio = if bound > 0.0 {
                sag / bound
            } else {
                f64::INFINITY
            };
            if is_boundary_chord(a, b) {
                c.n_boundary += 1;
                c.boundary_max_ratio = c.boundary_max_ratio.max(ratio);
            } else {
                c.n_interior += 1;
                c.interior_max_ratio = c.interior_max_ratio.max(ratio);
                if sag > tol {
                    c.interior_violations += 1;
                }
            }
        }
    }
    c
}
