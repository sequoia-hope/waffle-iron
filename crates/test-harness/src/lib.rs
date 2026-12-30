//! Test harness for agent-driven CAD development.
//!
//! Provides programmatic tools for scripting multi-step CAD workflows,
//! verifying correctness at every step, and generating diagnostic output.
//!
//! # Key Components
//!
//! - [`ModelBuilder`] — Fluent API for building and verifying CAD models
//! - [`oracle`] — Verification functions returning pass/fail verdicts
//! - [`report`] — Structured text model descriptions
//! - [`stl`] — STL export from RenderMesh
//! - [`helpers`] — GeomRef constructors, profile builders, mesh math
//! - [`assertions`] — Rich assertion helpers with diagnostics
//! - [`sketch_rank`] — Independent structural oracle for the sketch constraint
//!   solver (S4): a second computation of `params`, `rows`, `rank`, `dof` and
//!   the null space, by finite differences and an SVD
//! - [`sketch_corpus`] — The sketch corpus (S4): authored answers for
//!   `app/tests/cases/sketch/`, replayed through the solver, the agent door and
//!   the oracle by `tests/sketch_corpus.rs`

pub mod assay;
pub mod assertions;
pub mod cherchi_sidecar;
pub mod helpers;
pub mod kv2_adapter;
pub mod occt_sidecar;
pub mod oracle;
pub mod recording_kernel;
pub mod report;
pub mod sketch_corpus;
pub mod sketch_rank;
pub mod stl;
pub mod workflow;

pub use helpers::HarnessError;
pub use oracle::OracleVerdict;
pub use report::ModelReport;
pub use workflow::ModelBuilder;
