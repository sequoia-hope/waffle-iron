//! Assay — property-based testing module for boolean operations.
//!
//! Provides composable proptest strategies for generating CAD scenarios,
//! oracle-based property checkers, determinism verification, regression
//! corpus management, and coverage tracking.
//!
//! # Strategy Levels
//!
//! - Level 0: Dimension ranges
//! - Level 1: Sketch profiles (rect, circle)
//! - Level 2: Solid body specs (profile + extrude)
//! - Level 3: Boolean scenarios (two bodies + operation)
//! - Level 4: Degeneracy families (coplanar, coincident, tangential)
//! - Level 5: Chains (2-5 sequential operations)

pub mod catalog;
/// The corpus categorizer — the verdict of the corpus score, callable on any document.
pub mod categorize;
/// Kernel 1.0 Gate 3.7 — the degenerate-contact matrix generator and report.
pub mod contact_matrix;
pub mod corpus;
pub mod coverage;
/// CPU-budgeted subprocess and in-process case runner shared by categorized suites.
pub mod cpu_runner;
pub mod determinism;
/// EXACT analytic membership of a corpus document — the composed solid as a
/// closed-form point predicate, no tessellation and no kernel anywhere.
pub mod exact_membership;
pub mod exact_vs_mesh;
pub mod gen;
pub mod gen_complexity;
/// Canonical, bit-exact geometry hash of a result B-Rep (determinism, O7).
pub mod geometry_hash;
pub mod mesh_on_surface;
pub mod monotonicity;
pub mod occt_parity;
pub mod on_surface;
/// Kernel 1.0 Gate 3.1 — the 21-pair surface-pair matrix generator and report.
pub mod pair_matrix;
pub mod properties;
pub mod properties_v2;
/// Assay prospector library parts (`specs/assay_prospector.md`).
pub mod prospect;
pub mod randomized_runner;
pub mod regions;
pub mod runner;
pub mod scoring;
/// The twelve `smoke_*` scenarios of `tests/assay_kv2.rs`, as builders.
pub mod smoke_scenarios;
/// Kernel 1.0 gate 1.4 — the sampled curves of a STEP export, measured and refined.
pub mod step_refine;
pub mod strategies;
pub mod strategies_v2;
/// Independent topology oracle — genus of the composed operand solids.
pub mod topology_oracle;
/// Independent geometric oracle (spec `specs/assay_independent_volume_oracle.md`).
pub mod volume_oracle;
pub mod volume_oracle_doc;
