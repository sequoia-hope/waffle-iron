//! yang-rs in-crate unit tests (moved verbatim from lib.rs `mod tests`
//! — spec `specs/yang_rs_lib_decomposition.md`, increment 10). Shared
//! fixtures live here; group files glob-import this module.

#[allow(unused_imports)]
use crate::*;
#[allow(unused_imports)]
use std::error::Error;

mod adversary;
mod attribution;
mod boolean_functional;
mod construction_stage1;
mod face_boundary_loops;
mod i13_junction_overrun;
mod i5_seam_density;
mod i6_subres_pleat;
mod kv11_junction_line_metric;
mod kv14_chord_sided_band;
mod m4_substitute;
mod m5_case_iii;
mod m5_case_iv;
mod m5_k11_pair_chain;
mod m8_rim_override_provenance;
mod m8_rim_refine;
mod matching;
mod membrane;
mod n106_dt_bound;
mod n106_isometric_cdt;
mod n137_torus_plane_corner;
mod n178_subres_coplanar;
pub(crate) mod n2_junction;
mod n47_moved_weld;
mod n55_s44b_coincidence;
mod n72_cone_band_readback;
mod p0014_lpi_pencil_weld;
mod p3a_edge_overrides;
mod p3a_insertion_conformality;
mod p3a_junction_pierce;
mod p3a_junction_wiring;
mod p3a_wedge_dedup;
mod p3b_cylinder_pierce;
mod p3b_rim_insertion;
mod p3b_rim_pierce;
mod p3b_tube_insertion;
mod plane_weld;
mod s0_cluster_corner_weld;
mod s0_pair_chain_mixed_admission;
mod s188_envelope;
mod s194_edge_collapse;
mod s1_azimuth_merge_unequal_rings;
mod s1_chart_chord_seed;
mod s1_chart_crossing;
mod s1_cover_unroll;
mod s1_planar_chart_crossing;
mod s1_planar_neighbor_chords;
mod s1_ribbon_open_chain;
mod s1_self_contact;
mod s1_self_touching_loop;
mod s1_strip_seam_crossing;
mod s422_gauss_map;
mod s432_cone_section_step;
mod s433_generator_stage0;
mod s433_lone_point;
mod s433_model_tolerance_removal;
mod s433_tangent_relocation;
mod s434_chain_decimate;
mod s434_output_restore;
mod s434_refine_curves;
mod s43_curve_domain;
mod s43_tangency_newton;
mod s43_type_after_convergence;
mod s441_fig11b_classes;
mod s441_fold_rebuild;
mod s441a_split_winding;
mod s442_classify_after_update;
mod s442_side_labels;
mod s451_crease_domain;
mod s451_domain_region;
mod s451_interior_continue;
mod s451_seat;
mod s452_face_refine;
mod s452_failure_sites;
mod s452_missed_intersection;
mod s452_refinement_loop;
mod s452_under_resolution_ladder;
mod s453_carried_curve_overtake;
mod s453_curve_chains;
mod s453_intersection_chains;
mod s453_line_overtake;
mod s454_output_loop_crossings;
mod s455_edge_in_plane;
mod s45_boundary_domain;
mod s4_boundary_curve;
mod s4_circle_pair_corner;
mod s4_ellipse_pair_corner;
mod s4_line_curve_junction_metric;
mod s4_line_pair_corner;
mod s4_partner_hull_pair_plane;
mod s4_slab_junction_metric;
mod s4_torus_conic_corner;
mod s6_outer_loop_by_extent;
mod stage0_rim_projection;
mod stage1_cdt_flap;
mod t8_off_surface;
mod topology;

#[allow(unused_imports)]
pub(crate) use adversary::*;
#[allow(unused_imports)]
pub(crate) use attribution::*;
#[allow(unused_imports)]
pub(crate) use boolean_functional::*;
#[allow(unused_imports)]
pub(crate) use construction_stage1::*;
#[allow(unused_imports)]
pub(crate) use i6_subres_pleat::*;
#[allow(unused_imports)]
pub(crate) use m4_substitute::*;
#[allow(unused_imports)]
pub(crate) use m5_case_iii::*;
#[allow(unused_imports)]
pub(crate) use m5_case_iv::*;
#[allow(unused_imports)]
pub(crate) use matching::*;
#[allow(unused_imports)]
pub(crate) use membrane::*;
#[allow(unused_imports)]
pub(crate) use n2_junction::*;
#[allow(unused_imports)]
pub(crate) use topology::*;
