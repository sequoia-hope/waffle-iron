# Yang/Cherchi Implementation Deviations Log

**Purpose:** authoritative record of divergences between the Yang 2025 hybrid B-Rep/mesh boolean pipeline as specified in the paper (plus the Cherchi 2020/2022 reference implementations) and this codebase. Every entry carries exactly one **State**; the OPEN set is the paper-compliance backlog and MUST trend to zero.

**States:**

- **OPEN** — a temporary divergence. Remediation MUST be actively tracked (roadmap milestone, epic, or task). Investigation on a component with an OPEN deviation is blocked until the deviation is fixed or signed off (per `CLAUDE.md` "deviations are errors").
- **PERMANENT** — a deliberate, user-signed divergence (deliberate reference-bug corrections, in-scope substitutions, extensions beyond the paper, scope decisions). Not temporary, by explicit decision; the entry records the rationale. **A signature is a written rationale naming the user and the date** (governance A15.7). Nothing else confers this state.
- **DELEGATED** — a divergence the user was asked to sign and answered without a rationale ("no opinion", "I don't care", "you decide"), or that an agent self-signed under the P5 convention. Added 2026-10-14 by user directive (A15.7): *delegation is not approval; the paper is the spec.* A DELEGATED entry is **OPEN debt** — it counts with OPEN in the ratchet, its code stands until re-adjudicated, and it is re-adjudicated when its mechanism is next touched (resolve it, or write the case for keeping it and ask for a real signature). The forty-five entries re-graded on 2026-10-14 keep their original text; only the State line and the index row changed.
- **RESOLVED** — the implementation was brought into line with the paper (or the divergent code was deleted). Kept for the record.
- **HISTORICAL** — not a standing divergence: diagnosis/refutation journal entries, superseded mechanisms, and entries citing the deleted legacy `crates/kernel/`.

**Ratchet:** the debt count (OPEN + DELEGATED + PROPOSED) may only decrease. It may increase only when a newly discovered divergence is added WITH a tracked remediation. PERMANENT requires the user's signature — agent-proposed entries stay `PROPOSED` until ratified, and a delegation records as `DELEGATED`, never as PERMANENT (A15.7).

**The ledger moves with the code (Constitution P2, A15.7 point 4).** Every Yang-pipeline increment updates this file in the same commit: a new entry, an amendment to the entry whose mechanism it changes, or an explicit "faithful, no deviation" line in `docs/yang_tail_triage.md` citing the paper section. The thirty-eight conversions landed between 2026-10-05 and 2026-10-14 without this are the catch-up debt in the 2026-10-14 directive below.

**Numbering note:** there is no N51 — that investigation (F0064 #146 diagnosis, 2026-07-15) was recorded in session memory and task #146, never ledgered. The gap is intentional, not a lost entry.

---

## 2026-10-14 directive — delegation is not approval; the paper is the spec (governance A15.7)

The user, 2026-10-14, on the batch below: *"sometimes Opus would ask questions I didn't understand so I said I don't care, but the real answer is the paper is the spec. We are going to have to clean this up."* Consequences, recorded here and in `governance/ARCHITECTURAL_INVARIANTS.md` A15.7, `CLAUDE.md` §"Yang/Cherchi Deviations" and `docs/yang_functional_roadmap.md` §0.1/§0.2:

0. **What was already a rule, and was not followed.** "The paper is the spec" (Constitution, roadmap §0.1 2026-06-26, memory 2026-04-28) and "every Yang increment carries a deviations entry in the same commit — a merge blocker" (Constitution P2 clarification 2026-07-12, Definition of Done) both predate this directive. The second was skipped for every one of the thirty-eight conversions of 2026-10-05 → 10-14. The one rule that did NOT exist is the point of this directive: this file's own sign-off procedure said "if the user delegates, apply the recommended default" and "P5 convention ratified by delegation" — the ledger contradicted the paper-is-spec rule, and the ledger's version was the one followed. A15.7 closes that hole; nothing else here is new law. The enforcement gap on P2 is still a process gap (a check that a kernel commit touches this file or the triage ledger's "faithful, no deviation" line is the mechanical remedy; not landed).
1. **Every entry whose State cited the 2026-07-17 delegation, the P5 self-sign (N57), or no signature at all (N62) is re-graded `DELEGATED`** — forty-five entries: N5, N9–N47, N55–N57, N62, D14. N64 stays PROPOSED. **N7 keeps PERMANENT** on a different basis: closed-form exact SSI is what invariant A15.1 itself mandates, and the user approved the identical N1 rationale on 2026-05-28. Entry bodies are unchanged; the debt count at the foot of the index is the new headline.
2. **The P5 solo-operator convention is narrowed.** It still lets a shipped fix self-certify as SAFE (mutation-tested red/green pins, zero-WRONG corpus). It no longer lets a deviation self-certify as PERMANENT. A deviation shipped under P5 enters as OPEN with its remediation named, or as PROPOSED with the case for keeping it written out, and waits for a rationale signature.
3. **Sign-off requests are prose, not multiple choice.** The agent states the deviation, quotes the paper's prescription (`refs/text/*.txt` line cite), gives one recommendation, and asks whether the user accepts the divergence. "I don't care" is recorded as DELEGATED and the agent proceeds with the paper's form where it can.
4. **Catch-up debt, in priority order** (the 2026-10-14 audit, memory `feedback_paper_is_the_spec_delegation_is_not_approval`):
   - **N5 (curved Stage 1).** Graded "severity low, faithful-by-exactness" for planar faces; the curved half — "two rings plus chord-bound rim sampling, watertightness from shared rings rather than per-boundary CDT" — hosted P0013, P0016, P0031, P0037, P0038, P0039, P0057, P0044/P0054/P0058, and the positional-ring and one-sample-per-azimuth assumptions P0047 tripped. Every fix added a local sample arm to `RimAngleOverrides` in place of the paper's §4.1 d_ε iteration. N61 already holds the cone chart OPEN. Re-adjudicate as OPEN for curved faces; the zipper (`specs/stage1_azimuth_merge_unequal_rings.md`) is the first step toward §4.1.2 and should be named as such.
   - **N29 (§4.5.3 victim selection) — victim rule RESOLVED 2026-10-16 (Phase 2a: the paper's order; see the N29 amendment).** The exact-parameter reversal DETECTOR is a strengthening; the collapse-VICTIM ranking that replaced the paper's ordered "remove the next point and reconnect" (`refs/text/yang2025_hybrid_boolean.txt:746-748`) has been amended five times (N59, `yang_453_junction_protected_collapse.md` §3b–§3e) and the P0057 anchor shows it still collapsed an exact Stage-1 corner under attribution ranking. The structural remedy is N2's mesh update; until then the entry must name the victim rule as the open part.
   - **The weld band (N47, N55, N56) and its N58 repair** — containment rule LANDED 2026-10-16 for all three (N47 amendment; P0048 CONVERTED); the N58 repair goes with Phase 2b. A `moved×mint` weld at `TAU_MODEL·(1+scale)` manufactured the P0059 folds that inc-4c then repaired (the winding bug lived in the repair); kernel-v2's twin of N56's `subres` merged two exact junctions 3.4e-8 apart on a count tie (P0060); the model band was refuted at the rim composition layer by R0072's real 6e-8 points (2026-10-13). Rule to write into all three entries: a collapse keyed on the model band alone is forbidden; every collapse carries a carried-surface CONTAINMENT or incidence test (yang's `subres` has it; kernel-v2 KV15b gained it for P0060).
   - **N62.** "Whole-op refinement is strictly more refinement" was insufficient for P0031; the paper's local lens exists since 2026-10-10 and the entry must say so.
   - **N27.** Identity ceiling `TAU_MODEL` is the band R0072 refuted one layer over; it survives only because its population is override-onto-UNIFORM. Line references are ~200 lines stale (`:521` → `stage1_tessellate.rs:692`, `:855`).
   - **N64.** PROPOSED since 2026-09-27; behaved honestly in P0060 (its STOP window left the 1.47e-8 gap exact). Needs the prose sign-off request of point 3.
   - **The thirty-eight unledgered conversions** P0025–P0062 (less the open tail) of 2026-10-08 → 2026-10-14. Each needs either an entry (where it changed a mechanism this ledger owns: §4.5.3 sweep, §4.5.2 ladder, §4.3.3 guard arms, Stage-1 rim sampling, Stage-0 edge-in-plane, kernel-v2 collapses) or a "faithful, no deviation" line in the triage ledger with the paper cite. The triage ledger's per-case sections already hold the mechanism and the spec; the missing piece is the cross-reference to the entry whose rule they amended.
5. **Fine as they stand** (same audit): N33 (its conservative AABB was the correct mechanism and fixed P0041), N17 (one honest customer, R0023 — *corrected 2026-10-27: R0023's wall was Stage 0's `mixed-arc-lateral-unpaired` refusal (`rim_chords.rs:1783`), which is N25's; `map_yang_error` reports both with the same "coplanar input face pair" text (`kernel-v2/src/boolean/mod.rs:997-1009`), the source of the mix-up; R0023 now fails as `TessellationFailed { FaceId(9), "outer loop has fewer than 3 vertices" }`*), N7 (see point 1), the Cherchi arrangement entries N13–N24 (no customer since N69).
6. **Phase 0 landed 2026-10-14**: 11 gated-off experiment knobs and the dead machinery behind them deleted (net −7,216 lines, 71 tests on deleted code; N2 update, N50 note), the P2 pre-commit check live, the catch-up table below written. Corpus proof in `docs/yang_tail_triage.md` §"2026-10-14 (Phase 0)".
7. **Phase 1 landed 2026-10-14 (1a, 1b, 1e, 1c)**: the §4.5.2 refinement UNIT (`BRep::face_refine`), the failure-site RECORD (`boolean::failures`, T1/T2/T4 where detected, T4 again on the emitted body, T3b output-level curve crossings), the census on a shared AABB octree (and the measurement that every improper pair on CORRECT outputs is an un-retriangulated chord crossing — T3 waits for Phase 2), and the ONE loop `boolean::refine_loop` replacing both whole-op ladders and the lens (N62 → RESOLVED). First loop corpus: P0046 / P0050 / P0052 / P0062 ERROR → CORRECT, zero regressions. **Phase 1f landed 2026-10-14**: T6, the §4.3 near-miss check (`:525-530`), as a loop trigger — a pair of disjoint mesh triangles whose exact surfaces cross deeper than the model band, joined by the arrangement nowhere in their one-rings. Faithful in mechanism; the "Newton" the paper names is N7's closed-form substitution (exact signed distances on refined surface pieces), PERMANENT on N7's own basis. P0049 ERROR → CORRECT; R0023 UNSUPPORTED → ERROR one op earlier (kernel-v2 refuses a refined cap segment face — open); corpus 351C / 0W / 18E / 5EE / 0T over 374. Next: the arms-off corpus run, then the nine Stage-1 arms retire one per corpus run (`specs/yang_452_refinement_loop.md` §7) — the arms are T6's Stage-1 prediction and T6 is now the detection they stand in for. **T3c landed the same day**: the output-level §4.5.4 check WITHIN one face (a face's loops, read on their exact curves in its chart, must not cross and must wind with its material side) — faithful, `:752-758`; with it the §4.3.3 arm cluster (substitutes, N5 family) protects no corpus case (arms off: 351C, identical to arms on), and the rim × plane retry (a substitute) may no longer adopt a body carrying an output-level site. **The cluster was DELETED the same day** (cleanup step 2's first retirement; corpus 351C, identical to arms off) — four N5-family substitutes retired. 2026-10-15: T3c reads `SurfacePair` edges (a chord bridging two branches of the pair curve is an illegal output — faithful, §4.5.4); the cylinder-pair graze / pinch arm (a substitute) then protects nothing (arm off 353C) — **DELETED 2026-10-15 with its N75 extent ladder** (N75's mechanism retired: T6 + the loop fuse P0021), C0118 and P0051 converting; the loop now re-refines a region whose refined run STOPs without naming a face (faithful, `:667-668`). **The rim × plane graze arm and its detect-then-refine retry (substitutes, the #195 family) DELETED 2026-10-15** — corpus 357C / 0W / 12E / 5EE / 0T, zero regressions — once three faithful pieces landed: (a) a §4.4.3 watertightness failure ALWAYS names faces — the Stage-4 gate's Euler condition (an impossible-χ shell's over-covered edges) as T4, every Stage-5/6 `NonManifoldOutput` raise as T5 with the input face whose patch it was walking or emitting (a scoped context read only when the run ends in that error), so no reassembly STOP is faceless where the code knows its patch (§4.5.2 `:659-668`, "the parametric surfaces associated with the erroneous regions"); (b) T3c reads every output face's EDGES, chart or not (the §4.5.4 edge-validity half needs no chart); (c) the pair / triple relocation Newtons' evaluation-precision floor reads each surface's ANCHOR, `8·ε·max(|x|, |anchor|)`, in yang-rs and kernel-v2 alike — a reachability correction of the 2026-07-28 kind (the residual is measured from the apex / centre, so it rounds there), NOT a band widening: R0032's converged torus × cone point (apex 8.4e3 away) oscillated at 4e-13 against the seed-only 3e-13. P0029 / P0017 / P0020 / R0032 (the arm's customers) hold through the loop; P0042 / P0043 (the floor) and P0053 / P0055 (T5 faces) CONVERT. Same day: Stage 3's `SsiRefinementFailed` — the paper's own Case-IV "solving failure" (§4.3 `:528-532`) — names the faces on its edge (T1), faithful; the Case-IV phantom boost (`phantom_min_rim_segments`, a substitute) measured OFF protects C0117 and F0088, F0088 now recovering through the loop and C0117 waiting for Phase 2 (the paper RULES OUT a phantom rather than refining it away — its labels are per patch; ours are per arrangement cell, the N2 gap).
8. **The cleanup's plan of record is `specs/yang_faithful_cleanup.md`** (2026-10-14, user: *"ad hoc patches will destroy a kernel like this. the fixes must be principled. the principles are the paper"*): the substitution table (nine Stage-1 arms → §4.5.2; eight Stage-4 passes → §4.4.1/§4.3/§4.5.3), the phases, the knob policy, and the acceptance metric — REMOVAL with the corpus held, never a score.
9. **Phase 0's knob item landed 2026-10-16** (cleanup spec §4): the default-ON `0|off` kill switches of thirty-two landed mechanisms (Stage 0 edge-in-plane and plane weld, the §4.3.3 rule-out and tangent insert, the §4.3.4 insert / merge / decimation, the §4.4.1 cone / torus charts, Fig-11 fold merge, fan-of-one, carrier guard and on-curve merge, the §4.5.1 transit and emission, the edge-pinch split and its entry-only placement (N78), the junction line / slab metrics, P3a / P3b junction sampling, the overlay sub-resolution fusion (N26), the Stage-1 chart refine / seed / cover unroll, the #188 envelope, the M5 torus pairs, N77's component seam anchoring, and kernel-v2's ellipse sag and patch lift refine) are deleted with their off-branches, and the two gated-OFF experiments still in the tree (`YANG_S4_TRIPLE_POINT_ENABLE`, `KV2_ARC_CONFORM_CURVES`) with their code. No entry's mechanism changes — every deleted branch was the dead "off" leg of a mechanism its entry already records as always-on; the index rows of N77 and N78, which named their kill switches, now say the switch is deleted. Nine result-changing `census` / `stop` modes are listed OPEN in `docs/kernel_probe_registry.md`; the §4.5.3 switches went with Phase 2a-i (same day). Corpus proof: measured together with Phase 2a-ii, 358C / 0W / 11E / 5EE / 0T, the one move (P0048) attributed to 2a-ii's containment by probe and forced-off replay (`docs/yang_tail_triage.md` §"2026-10-16 (Phase 2a-ii + Phase-0 knobs)").
10. **Phase 2a landed 2026-10-16.** (i) The §4.5.3 sweep runs in the paper's ORDER on each curve C between its endpoints — N29's victim ranking deleted, its victim rule RESOLVED (N29 amendment); corpus unchanged. (ii) Every §4.3 collapse carries carried-surface CONTAINMENT — N47's weld gained it (N56 `subres` had it; N55 is identity) — **P0048 CONVERTED**, corpus 358C / 0W / 11E / 5EE / 0T. Next: Phase 2b, §4.4.1 merge-with-retriangulation (N2, N58). Phase 2b increment 0 (same day, print-only census, `specs/yang_441_phase2b_patch_update.md` §6): the paper's per-patch re-CDT already succeeds on 85 % of intersected patches at the planned site; refusals are θ-wrapping cylinder bands (105 cases), d(T) budget (31), chart crossings / degenerate input (36 + 38), torus / sphere charts (22). **Increment 1 (same day): the per-patch update is LIVE** — every intersected patch the rebuild accepts is re-triangulated before the repairs, with the directed-boundary postcondition (N2 update); corpus 358C, zero moves, 14,983 patches rebuilt. Increment 2 measurements (same day, spec §8): the unzip + membrane repairs OFF move F0067 / P0005 / R0059 / R0072 (DegenerateTriangle on patches the update refuses — bands, d(T) budget, chart crossings); a periodic BAND chart cuts `ThetaUnwrap` 396 → 7 but regresses F0064 / F0067 through a later triangulation-dependent pass (parked on branch `phase2b-band-chart`); the plan postcondition is strengthened to full local validity (no repeated vertex, no doubled directed edge), corpus unchanged 358C. **The band chart then LANDED the same day** once its two exposed latent defects were fixed in their own code: `rebuild_patch_planar` oriented by area vector (noise on a closed band — now by boundary), and the construct pass applied seam batches that changed their outer boundary (now refused); and the rebuild's d(T) budget was the replaced triangles' max (a relocated band certified 0.86 on a unit cylinder and a secant rebuild shaved 7 % volume — the corner-in-band pin) — now `min(old max, d_ε)`, the paper's bound; corpus 358C, no move, `ThetaUnwrap` 392 → 7, `ChordDegradation` 1,741 → 2,312 (spec §9).
11. **The loud ceiling landed 2026-10-16** (user sign-off "yes, stop loudly at the ceiling"; N66 amendment): the §4.5.2 loop adopts only an EMPTY failure set, surviving failures STOP as `RefinementExhausted`; corpus 358C → 350C, eight recorded failures that used to ship.
12. **The compliance-matrix catch-up landed 2026-10-17** (`docs/audits/yang_2025_audit.md`, built 2026-10-16 by walking the paper in order): fifteen new entries N80–N94 (§"Compliance-matrix catch-up" at the end of this file — the classify-before-update ORDER N80 is the deepest); N62 and N68 reopened OPEN; N2, N4, N7 amended; N70 and N79 added to the index; the P0040 catch-up row's "faithful" withdrawn (N87). The debt count went 47 → 64 — debt that existed and was not counted, not new debt.

### Catch-up ledger — the conversions of 2026-10-08 → 10-14 and the entries they amended

Written 2026-10-14 under the directive. Each row names the mechanism the conversion changed and the ledger entry whose rule it amended, or states that the change is the paper's own form. Detail per case: `docs/yang_tail_triage.md` §(date). "Substitute" marks a change that stands in for a missing paper mechanism and is slated for retirement by `specs/yang_faithful_cleanup.md`.

| case(s) | mechanism changed | entry amended / verdict | paper |
|---|---|---|---|
| P0025, P0027, incidence gate (10-08, 10-13) | Stage-4 triple-corner admission: junction-map enumeration → three distinct incident surfaces | **faithful** — §4.5.1 "s is a corner point where more than two surfaces meet" (`:639-640`); N30/N31 closed forms unchanged | §4.5.1 |
| P0028 (10-08) | §4.5.3 collapse victim ranks by incidence (§3d) | **N29 amended** — the ranking itself is the deviation; paper's order is remove-next-and-reconnect (`:746-748`) | §4.5.3 |
| P0029 (10-09) | #195 arm pays sub-render demands locally (apex-centred rim samples) | **substitute** for §4.5.2 local refinement (N5 family) | §4.5.2 |
| P0030 (10-10) | untouched-shell passthrough (`shell_contact_census`, set algebra on whole shells) | **N33 extended** — §4.3.1's 2d_ε check refined by §4.1 subdivision certifies untouched shells; outside the paper's interacting scope, as N33 | §4.3.1 |
| P0031 (10-10) | §4.5.2 LOCAL form: apex-centred lens on the faces a certificate names, then the ladder | **N62 amended → the paper's local form exists**; the lens is the seed of Phase 1 | §4.5.2 `:659-680` |
| P0032 + 3a/3b (10-10/11) | torus × plane `SurfacePair`; Stage-0 MIXED overlay vocabulary; torus owner's chord budget | **N37 extended**, **N25 extended** | §4.3, §4.5.5 |
| P0033 (10-11) | §4.4.2 carried-edge restoration re-types onto Hyperbola / SurfacePair with the §4.3.4 bound | **N60 amended** — faithful generalization | §4.4.2, §4.3.4 |
| P0034 (10-11) | Case-III guard gains the skew-axis PINCH verdict (Case V); kernel-v2 CDT neighbour-chord tags any twin face | **N75 amended** (substitute: the verdict is pre-emptive at Stage 1); kernel-v2 render CDT — no yang entry | §4.3.3 |
| P0035 (10-12) | kernel-v2 seam bridge clears boundary nodes by the render floor | kernel-v2 render tessellator — **no yang deviation** | — |
| P0036 (10-12) | §4.5.3 carried-curve overtake arm (exact parameter order) | **N29 amended** (second detector arm; faithful in direction, N29's posture) | §4.5.3 |
| P0037 (10-12) | self-contact guard halves the cylinder CHART bound | **substitute** for §4.1 d_ε certificate (N5/N61) | §4.1 |
| P0038 (10-12) | universal-cover chart for a sheared lateral | **N5/N61 amended** — a chart choice inside "discretize each patch independently" (`:397-402`); since 2026-12-31 the face chart walks every loop on the cover of its domain and the separate unroll is deleted (N61) | §4.1.2 |
| P0039 (10-12) | §4.5.2 STOP ladder runs to the ceiling | **N62/N67 amended — faithful**: "repeated if optimization failure persists" (`:667-668`) | §4.5.2 |
| P0040 + generalization (10-12/13) | §4.5.1 transit certifies the landing side; a crease's divider is its OTHER surface for every planar conic | ~~**faithful**~~ — §4.5.1 step rescaling onto the boundary curve (`:680-686`). **Withdrawn 2026-10-17 (N87):** the transit applies that step to a boundary / corner point, the class the paper sends to §4.5.2 (`:635-657`) | §4.5.1 |
| P0041 (10-12) | kernel-v2 body splitter clusters by orientation + containment | kernel-v2 — **no yang deviation**; adopted N33's conservative AABB | — |
| seed-5 adjudication (10-13) | harness: exact chain composes Subtract/Intersect; `NonManifoldVertex` names its vertex | harness + kernel-v2 diagnostics — **no deviation** | — |
| P0060 (10-13) | kernel-v2 KV15b sub-resolution collapse applies §4-I8 CONTAINMENT | **N56's kernel-v2 sibling amended** — the containment criterion is now mandatory for every collapse (directive §4) | §4.3 `:535-536` |
| P0057, P0047 (10-13) | §4.3.3 piercing-edge DIP arm; §4.5.3 ranks a Stage-1 mint as a corner (§3e) | **substitute** (dip arm, N5 family); **N29 amended** (§3e, the ranking again) | §4.5.2, §4.5.3 |
| P0059 (10-13) | inc-4c fan rebuild orients by `surface_normal_at`; DIRECTED-pairing postcondition | **N58 amended** — a repair that the paper's merge-with-retriangulation never needs (Phase 2b) | §4.4.1 |
| P0044, P0054, P0058 (10-13) | wedge arm cuts at surface roots; azimuth-merge ZIPPER; one rim sample per model-scale request; `merge_rim_points` TAU_WORK twins | **substitute** (wedge arm, N5 family); **N5 amended** (the zipper is the first §4.1.2 step); **N27 amended** (sample dedup at the composition layer; the model band refuted by R0072 at that layer) | §4.1.2, §4.3 |
| P0046, P0050, P0052, P0062 (10-14) | the ONE §4.5.2 loop `boolean::refine_loop` replaces both whole-op ladders and the lens | **N62 RESOLVED** — faithful, "refine … and repeat" (`:650-680`) | §4.5.2 |
| P0049 (10-14) | §4.3 near-miss check T6 as a §4.5.2 loop trigger (`shell_contact::contact_pairs`, `failures::missed_intersection_sites`) | **faithful** — the paper's detection after the arrangement; its Newton is **N7**'s closed-form substitution; it is the mechanism the Stage-1 arms (**substitutes**, N5 family) stand in for | §4.3 `:525-530`, §4.5.2 |
| C0118, P0051 (10-15) | T3c reads `SurfacePair` edges; cylinder-pair graze / pinch arm + N75 ladder DELETED; a faceless refined STOP re-refines its region | **faithful** (§4.5.4 `:752-758`, §4.5.2 `:667-668`); **N75 retired** | §4.5.2, §4.5.4 |
| P0042, P0043 (10-15) | pair / triple relocation Newton floor `8·ε·max(|x|, |anchor|)` (yang-rs + kernel-v2) | **faithful** — evaluation-precision reachability, the 2026-07-28 correction's own rule; no band widened | §4.3 |
| P0053, P0055 (10-15) | a Stage-5/6 `NonManifoldOutput` raise names its patch's input face (T5); the Stage-4 Euler failure names its over-covered edges' faces (T4); rim × plane arm + retry DELETED | **faithful** — §4.5.2 refines "the parametric surfaces associated with the erroneous regions" (`:659-668`); the #195 substitute retired | §4.5.2, §4.4.3 |

Rows above cover P0025–P0062 less the open tail (P0045, P0048, P0056, P0061) and P0026 (adjudicated, not a mechanism change).

## Sign-off batch 2026-07-16 — RESOLVED BY DELEGATION (2026-07-17) — **RE-GRADED DELEGATED 2026-10-14, see the directive above**

Presented 2026-07-16; the user's answer (2026-07-17) was **"i have no opinion on A B C"** — an explicit delegation, not an approval of substance. Disposition: the recommended defaults were applied under that delegation, and each affected entry's State line records it verbatim. Concretely: **batch A** (N5, N9–N18) and **batch B** (N19–N47, N55–N56) are PERMANENT; the **P5 solo-operator convention is ratified by delegation** (shipped-fix deviations may self-sign given mutation-tested red/green oracles + full-assay 0-WRONG); **batch C** (D14) records the analytic-primitives-only scope. If the user later forms an opinion, any of these dispositions can be reversed — the delegation, not the substance, is what was decided.

---

## Status index (every entry, one line)

| ID | State | Entry |
|---|---|---|
| D1 | HISTORICAL | Simplified earcut used where Yang §4.4.1 specifies CDT |
| D2 | RESOLVED | Extra post-tessellation repair pipeline (legacy S-H residue) — REMOVED |
| D3 | HISTORICAL | §4.5.4 illegal-intersection detection/removal absent |
| D4 | HISTORICAL | §4.5.2 global re-tessellation instead of localized refinement |
| D5 | HISTORICAL | §4.4.1 r_A = r_B = r identification — PARTIALLY ADDRESSED via plane-intrinsic origin |
| D6 | HISTORICAL | §4.4.1 Fig 11 split/merge/insert procedures unclear |
| D7 | HISTORICAL | §4.4.2 patch segmentation: flood-fill vs Cherchi 2022 per-patch ray-cast |
| D8 | HISTORICAL | §4.5.1 boundary step rescaling via surface-switching |
| D9 | HISTORICAL | §4.1.2 per-surface u-v CDT for adjacency handling — PARTIALLY ADDRESSED |
| D10 | HISTORICAL | Tessellation density not fully `d_ε`-driven |
| D11 | HISTORICAL | `d_ε` computed from combined-AABB across both solids |
| D12 | HISTORICAL | O(n²) broad-phase intersection detection vs octree |
| D13 | HISTORICAL | Gauss-map check uses triangle-normal dot product, not Theorem 4.1 cones |
| D14 | OPEN (reopened by the user 2026-10-27; resolved by roadmap F5a — the surface interface and carried parameter coordinates — and F5b's first non-analytic instance) | No NURBS / Bézier surface support; only analytic primitives. The analytic-only code is inventoried in `docs/audits/f5a_surface_matches.md` (2026-11-17, F5a increment 4): the class-(c) closed forms (implicit evaluation, projection, per-type bounds, closed-form curves) a B-spline instance cannot take, and the class-(b) rules still narrowed by surface type, each named against the milestone that answers it |
| N1 | RESOLVED | Stage-2 labels taken from the C++ sidecar, not a native arrangement |
| N2 | OPEN — per-patch re-CDT LIVE 2026-10-16 (85 % of intersected patches); refusal classes + repair retirement open (2026-11-24: lapping triangles are replaced inside the update, `repair_fan_cluster` deleted; 2026-11-29: the part rebuild of a d(T)-refused patch, `rebuild_patch_folds`, deleted — it rebuilt nothing on corpus, sweep or seed 6; the construct pass's conic reorder deleted — no chain reached it out of curve order on those three nets; its line collapse stands in for emission and stays; its §4.3.4 refinement is deleted, the refinement being made in Stage 4, N81; 2026-12-01: the Fig. 11(a) chain reading takes a point relocated past two or more chain vertices, customer F0072 — the split of the stretched edge at the passed vertices is a reading of `:561-562`, signed by the owner the same day; 2026-12-01: a patch the same-surface merge made of several input faces is updated one face at a time, so a mixed attribution is no longer a refusal); apex-interior refusal 2026-10-22 | Stage-4 mesh-updating / CDT absent (relocation-only) |
| N3 | RESOLVED | §4.5.3 collinear/degenerate-tangent treated as healthy (logic inversion) |
| N4 | RESOLVED | Face provenance via centroid-proximity, not §4.2.3 barycentric implicit mapping |
| N5 | DELEGATED (A) | Stage-1 discretization bypasses the unified §4.1 d_ε-iterate + §4.1.2 CDT framework |
| N6 | RESOLVED | §4.5.4 illegal self-intersection — detection SHIPPED 2026-07-17 (#173, two-layer); closed as detection-shipped by user ratification 2026-07-17; removal tracked under N2/#169 |
| N7 | PERMANENT | Stage 3 uses closed-form algebraic SSI instead of §4.3 Newton/geometric optimization (2026-12-31: the closed form names the curve; WHICH curve an edge is on is read after §4.3's optimization of its points, `stage3_ssi::type_after_convergence`) |
| N8 | RESOLVED | Stage 0 (§4.5.5 coplanar) verified NATIVE-need, not sidecar-delegated |
| N9 | DELEGATED (A) | Planar non-convex / holed Stage-1 tessellation uses no-Steiner CDT (spade) |
| N10 | DELEGATED (A) | Stage-5 intersection-edge classification gated by on-both-surfaces predicate (PR-YR18) |
| N11 | DELEGATED (A); 2026-12-31: the Stage-3 site is deleted (an edge is typed after its points converge) — the Stage-4 circle relocation guard stands | sphere section `Circle` membership uses a projection-scaled radial band (PR-YR19) |
| N12 | DELEGATED (A) | Stage-6 face resolution ranks ties by exact-vs-band tier (PR-YR20) |
| N13 | **RESOLVED** (2026-10-27, literature check `docs/audits/cherchi2020_lit_check.md`, independently reviewed: every AR1 deferral is now built — `create_tpi` `enforce.rs:525`, `check_single_no_coplanar_edge_intersection` `intersection_points.rs:773`, `classify_coplanar_pair` `:353-383`) | PR-CR-AR1 builds explicit+LPI points only; TPI deferred to AR2 (scope correction) |
| N14 | DELEGATED (A) | PR-CR-AR2a point/edge insertion: readable `splitSingleTriangle` with a uniform on-edge check; structural LP… |
| N15 | **RESOLVED** (2026-10-27, literature check: `with_gp!` dispatch deleted, TPI construction live at `enforce.rs:436-504`) | PR-CR-AR2b Cycle C1 TPI routing: macro dispatch (faithful) + the createTPI STOP (blocking re-scope to C2/AR3) |
| N16 | DELEGATED (A) | PR-CR-AR3a constraint enforcement: per-work-item `source_tri` replaces the global `seg2tris`; deep-recursio… |
| N17 | **RESOLVED** (2026-10-27, literature check: `DeferReason::Coplanar` has no constructor left; the still-live `deferred_pair_must_defer` path (`soup.rs:658, 800`, via the SingleCoplanarEdge guards) is N16's, as is the coplanar-TPI wall U-CH-5. R0023 was NEVER this entry's customer — see N25) | PR-CR-AR3b coplanar/single-coplanar-edge: defer ONLY a real intersection AR1 cannot construct; benign touch… |
| N18 | DELEGATED (A) | PR-CR-AR3b exact-coordinate canonicalization welds coincident implicit points across triangles |
| N19 | DELEGATED (B) | PR-CR-BL2 ray perturbation: one coherent offset per attempt; winner-less events skip (C++ early-break quirk… |
| N20 | DELEGATED (B) | PR-CR-BL2 in/out: ray-parameter-ZERO hits are discarded (C++ keeps them and mislabels point-touch inputs) |
| N21 | DELEGATED (B) | PR-KV4-F1 in/out: rational-ray fallback where the C++ exits ("requires exact rationals") |
| N22 | DELEGATED (B) | Stage-6 degenerate-arrangement children: fold-sliver exclusion + loop T-subdivision |
| N23 | DELEGATED (B) | Patch-label flood tolerates COMPATIBLE (subset) labels at coplanar-sheet borders; DISJOINT stays loud |
| N24 | **PERMANENT** (user-signed 2026-10-27: "accept n24"; UL-04 hardened 2026-10-27 across `collinearity.rs`, `point_in_triangle.rs`, `simplex_location.rs`) | orient2d/orient3d: exact-rational zero-certification (Shewchuk underflow hole) |
| N25 | DELEGATED (B) | Stage-0 §4.5.5 generalized to n-ary plane groups + tessellated (disc/annular/mixed) faces |
| N26 | DELEGATED (B) | Overlay f64-emission fused collapse (§4.5.5 identical-mesh at rounding resolution) |
| N27 | DELEGATED (B; scope widened to `Curve::Ellipse` 2026-10-27, F6; re-adjudicate at F5) | Stage-1 rim-override merge onto a coinciding uniform sample (producer/consumer of N26) |
| N28 | DELEGATED (B) | Torus-profile rim crossings: CapLateral torus arm + poloidal opposite-rim projection |
| N29 | DELEGATED (B) — victim rule RESOLVED 2026-10-16 (paper order); 2026-12-09: a closed chain a removal reduces to its endpoint and one point loses that point, and so does one whose two ends a same-point merge joins, where the surfaces cross (a reading of `:746-751`, signed by the owner 2026-12-09 for the first site); 2026-11-28: the paper's angle band is the test of every site on one planar conic — parameter order is left on surface-pair curves and on a conic stored with opposite normals; 2026-11-28: a chain is walked the way its curve's tangent `n_A × n_B` points and from no vertex number (a reading of `:736-742`, signed by the owner 2026-11-28) | §4.5.3 reversed-point correction via EXACT conic parameters (not the paper's discrete tangent-angle proxy) … |
| N30 | DELEGATED (B) | Circle × parallel-plane-line junction closed form (§4.4.1 relocation onto both incident curves) |
| N31 | DELEGATED (B) | Cone-ellipse & cone-hyperbola SAME-TYPE junction routing to the triple relocation (KV16 / KV16b) |
| N32 | DELEGATED (B) | Stage-6 output arc orientation obeys the CCW-minor input convention |
| N33 | DELEGATED (B) | Disjoint-union passthrough (A ∪ B with A∩B=∅ is the disjoint sum — outside Yang's interacting-solid scope) |
| N34 | DELEGATED (B) | KV6a-tilted: full-turn revolve alternation gate narrowed to consecutive-annuli only |
| N35 | DELEGATED (B) | KV6d: closed-torus & on-axis-sphere full-turn revolve + Stage-4 bounded-face containment guard |
| N36 | DELEGATED (B) | Tolerance-vocabulary consolidation (TAU_EVAL) + named surviving divergences |
| N37 | DELEGATED (B) | Sphere×cylinder and sphere×cone general position → procedural SurfacePair |
| N38 | **RESOLVED 2026-12-30** (with N85: the cone arm reads the owner's one model-AABB `d_ε`; the per-band bound is read by no production path) | Stage-3 cone-owning-edge selection tol bound to the EDGE's OWN cone band |
| N39 | **RESOLVED 2026-12-31** (Stage 3 types an edge after its points converge, `specs/yang_f4_type_after_convergence.md`; the factor has no reader — `surface_pair_point_amplification` is a test-only oracle) | Cone∩plane conic curve-distance amplification (the N38 follow-up) |
| N40 | DELEGATED (B) | Backtrack-spike normalization of chained-boolean-drift operand loops |
| N41 | **RESOLVED 2026-11-06** (cancellation RETIRED, roadmap F2: subsumed by the N106 inc-2 separation; a residual membrane is a loud `s4-doubled-membrane` gate failure + §4.5 T4 site) | Doubled-membrane removal at the Stage-4 shell gate (the χ=3 sub-layer of the #146 non-2-manifold class) |
| N42 | DELEGATED (B) | Stage-6 planar-face GROSS-non-planarity self-check (producer-contract enforcement for the #146 off-plane em… |
| N43 | DELEGATED (B) | Stage-6 geometric attribution measures a `Plane` face by its triangle's WORST vertex, not the centroid (the… |
| N44 | DELEGATED (B) | Mixed-orientation side-A faces in an n-ary coplanar plane group (M8 slice h, task #147) |
| N45 | **RESOLVED 2026-12-31** (Stage 3 types an edge, and the Stage-4 line relocation reads its line, from the edge's converged points — `specs/yang_f4_type_after_convergence.md`; `select_disjoint_line_by_distance` is a test-only oracle) | Stage-3 SSI position tie-break for CROSSING cone-apex generator lines (R0008, task #163) |
| N46 | DELEGATED (B); 2026-12-31: no edge's line is chosen by the band at either stage (an edge is typed after its points converge) — the band stands as the Stage-4 line relocation's TRAVEL budget only | Exact cylinder∩plane generator-line membership band (R0026, task #164) |
| N47 | **RESOLVED 2026-11-28** (the weld DELETED, roadmap F2: its call ahead of the §4.5.3 sweep went with its same-point pairs to N55's classes, and its call after the sweep had no result of its own — with it off every corpus result and every rotation-sweep line is the same, the Stage-5 sub-resolution collapse (N56) taking the segment between its band pairs) | Coincident relocated-vertex weld before topology emission (defensive producer invariant; render-collapse tw… |
| N48 | HISTORICAL | Render-collapse twins (R0012/R0098) are GENUINE, sidecar-certified: root-caused to Stage-0 overlay near-coi… |
| N49 | HISTORICAL | Refutation of N48's scoped fix: input-column snap breaks boundary-shared seams; the event-column merge must… |
| N50 | HISTORICAL | f32-render-twin weld before topology emission (Stage 5/6; the shipped fix for R0012/R0098, task #166) |
| N52 | HISTORICAL | Re-scoping the Stage-4 "LRR cluster": it is a heterogeneous hard tail, NOT one relocation-region class wait… |
| N53 | HISTORICAL | Retire the four non-compliant tolerance welds (Yang-paper-compliance north star, #169 / #170) |
| N54 | HISTORICAL | Stage-0 event-column canonicalization is REFUTED at the overlay level (the N53 "compliant replacement" for … |
| N55 | DELEGATED (B) — amended 2026-11-26: the ordered scan is DELETED, the same-point classes are merged in its place all at once (five of six merges are §4.3.3's removal); since 2026-11-28 the merge runs first right after the relocation, ahead of §4.5.3, and again ahead of the update; since 2026-11-28 two intersection points on one intersection loop are one class whether or not a mesh edge joins them (§4.3.3's "another point on the same loop"; F0059 m3 answered), never two sheets of one line pinch; still an index rewrite ahead of the CDT, and the survivor keeps its own face record | the `subfeature` weld was Yang §4.4.1(b) all along; retighten its criterion → COMPLIANT always-on merge (re… |
| N56 | OPEN (was DELEGATED, batch B; 2026-11-30: the band's reading — §4.3.3's "too close" is closer than the paper's d_p, `:743-745` — signed by the owner; open: the removal for a build with no optimization, made at the Stage-5 driver, and what the signature does not cover — the `(1+scale)` factor, the min-index survivor, the containment rule); 2026-11-28: `subres` is the one removal at the model tolerance `TAU_MODEL·(1+scale)` since the `coincident` weld is deleted (N47 RESOLVED); 2026-11-29: it is made in Stage 4, right after the same-point merge and ahead of the §4.5.3 sweep and the §4.4.1 update — the paper's place (`:535-536`) — for every build that enters Stage 4; the band measured 2026-11-29: off, P0007 is WRONG and P0005, R0019, R0085 stop loudly | `coincident` and `subres` are genuine Yang §4.3 operations; reinstate them → 232C→240C, 0W; `f32` is the so… |
| N57 | DELEGATED (P5 self-sign) | #178 sub-resolution coplanar-gap STOP: cross pair of DISTINCT parallel planes (gap above rounding noise) re… |
| N58 | **OPEN** (reopened 2026-10-30; amended 2026-11-24: `repair_fan_cluster` and its seam-order canonicalization are DELETED — the §4.4.1 update replaces lapping triangles by the CDT of their boundary. What stays open is the chain decimation: `stage4_chain_decimate::decimate_patch_chains_441` decimates arrangement polylines by forward §4.3.4 where the paper inserts by parameter-domain midpoint subdivision, the `0`-operand-vertex closed-loop `point_cmp` start sample, and `N105` class-(b) elision) | §4.4.1 polyline chain decimation (formerly also the #169 P3b inc-4c Stage-4 post-merge fan re-CDT + seam-order canonicalization) |
| N59 | RESOLVED 2026-08-24 (same-session fix; P5 convention) | §4.5.3 reversal sweep covered TYPED chains only — pair-relocated (untyped) chains never swept; fixed by the pair-site arm (spec `yang_453_pair_chain_reversal.md`), R0028+R0025 convert, R0032 advances to a NotSupported boundary |
| N60 | RESOLVED (flipped always-on 2026-08-26; blockers R0054/F0085 fixed structurally; amended 2026-10-30 — every chord between two different surfaces, one curved, typed from carried curves or the surfaces' intersection) | §4.4.2 output boundary-curve restoration — carried same-input circles re-typed onto their input rims; the KV9-F2a fold family's owner |
| N61 | **RESOLVED 2026-12-31** (roadmap F5b item 3, increment 2: a cylinder or cone chart face is the §4.1.1 grid and one constrained triangulation, `stage1_tessellate::face_mesh`; the cylinder's seeded refinement of 2026-09-11 is deleted with its halving ladder) | Stage-1 curved chart CDT (holed / partial laterals) was boundary-only — no §4.1 domain triangulation to d_ε; interior diagonals exceeded the chord budget downstream bands read back (R0026) |
| N62 | **OPEN — reopened 2026-10-17** (matrix M-1: whole-op recompute, region from the site not C_p, no splice); the loop itself landed 2026-10-14 (Phase 1c), its ceiling LOUD 2026-10-16 | §4.5.2 refines the WHOLE op at d_ε/2, d_ε/4 under the Q3 guard shell instead of the traversed patches + one-ring with a local splice — strictly more refinement, paid only by an already-failed op |
| N63 | RESOLVED (2026-09-21, B2 pipe checkpoint 1) | Stage-4 torus implicit-pair relocation STOPped on an operand's OWN G1 cylinder↔torus rim (a tangent pair, rank-deficient by construction) although the vertex lies on the shared rim exactly; now skipped at a tangent pair off the intersection curve. NOTE: the projection of an operand's own transversal rim vertices is KEPT — it corrects Stage-1 samples of recovered rims that sit off the torus (R0026), a §4.4.2 restoration gap in its own right. **EXTENDED 2026-10-02 (SI5 C5b)**: the same skip in the TRIPLE arm (torus + two partners) for an operand's own vertex where the torus is tangent to either partner — every fillet CORNER is one (torus G1 to the cylinder it rounds + the third face), and the first boolean on an ingested fillet STOPped there (`LocalRefinementRequired`, `relocate_onto_implicit_triple` None); a tangency ON an intersection curve stays the loud STOP |
| N64 | PROPOSED (extension, 2026-09-27, P0001; paper silent; awaiting a prose sign-off request — A15.7; amended 2026-11-13: arm 2's customer measured) | §4.5.5 is applied one dimension DOWN: an edge (or vertex) of one operand within the #178 coincidence line of a partner planar face is identified onto the plane and its sub-segments inside the face become identically-sampled shared mesh edges (crossings minted into every copy of both crossed edges, inside endpoints as interior Steiner points, the sub-segment as an interior CDT constraint). The paper's §4.5.5 addresses coplanar FACE pairs only; its stated rationale (discretization does not maintain coplanarity) and remedy (identical sampling on the shared part) are what the arm implements |
| N65 | RESOLVED (2026-09-27, P0002) | The §4.3.3 Case-IV per-claim verdict judged the EDGE ("any exact root inside the segment" ⇒ valid) instead of the vertex's OWN solution; a line × quadric solve with one in-segment root and one beyond the edge passed the vertex sitting on the far root, the phantom loop stayed MIXED and rode into Stage 6 as `ring rejected by CDT`. Now the vertex's own root (the nearest) is judged, per the paper's "no solution in one of the two parametric domains" — a statement about the solution, not the edge (spec `yang_433_case_iv_corner_phantom.md` §9) |
| N66 | RESOLVED (2026-09-28, P0003) | Stage-4 relocation of a BOUNDARY point (one operand's model edge crossing the other's face) accepted any exact root of the extended surfaces — a circle × plane root past the plane face's edge, a line × torus root past the torus face's rim — and nothing asked whether the solution lay within the face's domain (§4.5: "cannot converge to a distance of 0 WITHIN THEIR DOMAINS"); the phantom junctions rode into Stage 6 as a stray edge the render tessellator declined. Now `boundary_domain_postcondition` (creases from the operand's B-Rep edges, a divider plane + extent per crease, the §3t sign test) records the fires and the op-level §4.5.2 ladder (`refine_452_domain`, deleted 2026-10-14 — now `boolean::refine_loop`) adopts a fire-free rung, else the natural output stands and the fires are inventoried — a hard STOP would convert five CORRECT gear cases the ladder cannot reach (spec `yang_45_boundary_point_domain_certificate.md` §7). **Amended 2026-10-16 (user sign-off): the ceiling is LOUD** — the loop adopts only an empty failure set; surviving failures STOP as `RefinementExhausted` (corpus 358C → 350C, eight recorded failures that used to ship) |
| N67 | RESOLVED (2026-10-03, P0015) | The §4.5.2 op-level ladder treated its UNDER-RESOLUTION certificate as a futility PROOF: a demand past `REFINE_452_MAX_FACTOR` yielded an EMPTY rung list, so the op ran no refinement at all and its Stage-4 STOP stood by construction. The paper's loop skips no rung on a prediction — "The above procedures are repeated if optimization failure persists. The algorithm is guaranteed to terminate since the mesh intersections converge to the spline surface intersections under refinement" (`refs/text/yang2025_hybrid_boolean.txt:665-670`, §4.5). Measured on P0015: demand 159.37, and the op CONVERGES at `d_ε/32` (0 unpaired, 0 improper) while the certificate still read 9.96 — the inequality `d_ε/f < |d_far(q)|` is SUFFICIENT for placing that corner, never NECESSARY for a watertight output, and the re-measured demand is exactly `demand / f` (the corner clearance is refinement-invariant), so it carries no new information per rung. The ceiling now BOUNDS the ladder instead of vetoing it: a demand outside the budget runs the whole budget `[2, 4, 8, 16, 32, 64]` under the unchanged Q3 guard shell (spec `specs/yang_452_local_refinement.md` §10). The skip of rungs below an IN-budget demand is untouched and recorded as open in §10.5 **Amended 2026-10-25 (user-signed, "slow and correct"): the one loop's signature-repeat convergence monitor is deleted and `FACE_REFINE_MAX` is 8 → 16.** P0056 / F0067 read flat failure sets through ×8 and converge at ×16. |
| N68 | **OPEN** (the rule-out acts only on closed components, by STOP-and-refine; no build measured has a curve with no converged point, so the filter of `specs/yang_f3_i2_case_iv_filter.md` §5 is unbuilt; C0117 and the 1e-5 wall are Case V and clear by refinement, N67 amendment 2026-12-22) | The §4.3.3 Case-IV rule-out only fires on a CLOSED component of refuted corners, so a phantom BUMP on a REAL intersection curve is never ruled out — the paper rules out per SOLUTION, not per loop. Two sub-gaps feed it: a claim whose shared edge is CURVED is declined outright (`CURVED-EDGE`, no verdict either way), and the §4.5.2 under-resolution demand is dropped whenever the clearance bound floors at 0 — which the 65-sample Lipschitz slack `len/128` guarantees for a short land on a long edge (P0013: a 9.2807e-6 land on a 5.1769e-3 edge). P1 fixed the clearance exactly (cylinders); the rule-out's loop shape and the guard's default-off state remain |
| N69 | **RESOLVED** (corpus-proven 2026-10-03 late evening UTC: 322C/0W/9E/5EE/0T over 336, one move, zero regressions; P0023/P0024: graze-aware §5 ray selection LANDED always-on with the kill switch `CHERCHI_GRAZE_AWARE_RAY=0`; corpus NOT re-measured — the `full_corpus_categorized` flip proof is OWED, see the dated section below) | Cherchi 2022 §5 in/out classification picks the FIRST non-border explicit patch vertex and casts a +X ray, and never checks that the ray crosses the other input TRANSVERSALLY. When the origin sits on a shared edge the ray runs ALONG an edge of the other operand — its line is the intersection of two of that operand's face planes, so it is coplanar with both and crosses neither — and the degenerate vertex/edge ring resolution (`perturbRayAndFindIntersTri`) counts exactly ONE hit where a graze must count 0 or 2. The nearest-hit orientation then reads "entering" and the whole patch is labeled INSIDE the other input. Measured 2026-10-03 on two 10 mm cubes meeting along one edge, flush in the third axis: `Intersect` returns a copy of operand A (volume 1.0000000000000002e-6 m³, A's own) and `Union` returns one operand, dropping the other — a SILENT WRONG, no STOP, in 2 of 3 orientations (the third's ray misses the other operand and is correct). NOT a port divergence: the C++ reference `mesh_booleans` was run on the same two meshes and emitted byte-identical labels (`0 | 1 | 0` for all 12 of A's triangles) and the same operand-copy output, so cherchi-rs is in exact parity and the METHOD has no answer here. The paper's own remedy shape exists one branch over — the rational fallback already retries axes when "all three axis rays graze input geometry exactly" — but the f64 explicit branch, which is what production takes, has no graze test and no retry. Remediation: reject a candidate ray that is coplanar with any candidate triangle of another label it meets, and try the next origin/axis (exact, and byte-neutral on every non-grazing input). **LANDED 2026-10-03 late** as an always-on rule with the `CHERCHI_GRAZE_AWARE_RAY=0` kill switch: all three orientations of the fixture now return the HONEST answers (`Intersect` ⇒ `EmptyBooleanResult`, `Union` ⇒ `InvalidBooleanOutput("an undirected output edge is not used by exactly two directed edges")`) and the containment net stays silent. The corpus was NOT re-measured in the landing session (a `full_corpus_categorized` run was already in flight) — the flip proof is OWED |
| N70 | RESOLVED (2026-10-03, P0014) | The arrangement's LPI pencil at a near-on-plane operand vertex had no reconciliation (row added 2026-10-17; it had been missing from this index) |
| N71 | RESOLVED (2026-10-03, P0017/P0018) | kernel-v2's developable-patch material-CCW postcondition (`validate_cylinder_patch` / `validate_cone_patch`) measured its chart winding on a VERTICES-ONLY shoelace — every boundary edge replaced by its chart CHORD. A loop's winding is a property of its boundary CURVES: the planar arm has always known this (`geom::planar_loop_signed_area` adds each arc's exact circular-segment area to the chord polygon's), and §4.1's parametric-domain triangulation is defined on the domain bounded by the curves' images, not their chords. A patch whose boundary curve bulges further across the chart than the patch is wide therefore read the OPPOSITE sign and the kernel rejected its OWN correct output. Measured on P0018's `FaceId(27)`: an oblique plane∩cylinder ellipse arc whose chart image `h(θ) = 349.0216 − 221.2497·cos(θ − 0.42957)` dips to 127.77 at θ = 0.4296 while BOTH its endpoints and the whole 7-chord return polyline sit at 143.79–147.87 — chord shoelace −4.575 (a hole) against a canonical-chart +18.305 (material); on P0017's cone sliver, −6.723e-7 against +7.175e-8 (the chord polygon also overstates the area ~9×). Both arms now append each boundary curve's chart image via `tessellate::sampling` (`arc_interior_samples_frac`, `ellipse_interior_samples`, `hyperbola_interior_samples`, `surface_pair_edge_samples`) at the canonical chord density `RENDER_CHORD_TOLERANCE_REL` — the same polygon the render CDT triangulates (crate hard rule 5, one engine). Net winding, the band/apex-cap `mean_h` rules and every other tier are untouched (`mean_h` still reads loop VERTICES only). The quartic `SurfacePair` chart image has no closed form, so unlike the planar arm this is the canonical chart polygon rather than an exact integral — the exact closed forms for the conic arms (`h(θ)` sinusoidal on a cylinder, `τ(θ) = D/(n·â + tanα·B·cos(θ−φ))` on a cone) are the open refinement |
| N73 | RESOLVED (2026-10-03, P0019) | `from_yang_brep`'s full-circle sense derivation (`n_for`) admitted only two witnesses — a planar cap use, or `derive_curved`'s leaving-edge reading, whose surface match listed `Cylinder` and `Torus` only. A **cone** fell into its `_ => return None` and could never be read at all; and a band in the ANNULAR form (outer loop = one rim, inner loop = the other — how yang emits a surviving untouched lathe band, the seam being representation gauge, not boundary) has no edge leaving the anchor for that reading to use. So a lathe body with no planar cap anywhere — P0019's genus-1 ring of FIVE cone bands, from a non-convex profile revolved about an external axis — STOPped with `InvalidBooleanOutput("full-circle edge sense is underivable …")`, the wall R0004 once hit. §4.4.2 gives each boundary curve its sense from the patch it bounds (`refs/text/yang2025_hybrid_boolean.txt:574-605`, the `d_ε` contract at `:447-451`), with no planar neighbour anywhere in it; and the rule was already stated and ENFORCED twice in-repo — `validate_cone_face` and `validate_cylinder_face`, word for word ("each rim's traversal axis points TOWARD the opposite rim for an outward (solid) band", AWAY on a cavity wall) — and is the same law the SI5 STEP ingest derives a rim's traversal from (`specs/step_import_si5_exact_analytic_ingestion.md`, "Which way a rim circle is traversed is derived, never read"). It needs only the face's own two rim centres, which the annular form supplies as readily as the seamed one. `derive_axis_band` now reads it from the face's WHOLE rim inventory (either loop), appended to `n_for`'s ladder AFTER both existing readings so the increment is purely additive. Declines loudly on ≥3 rims, a rim axis disagreeing with the face axis, coplanar rim planes, and the single-rim APEX cone form (whose rule is "toward the apex" and has no producer here yet); the SPHERE deliberately keeps no arm, since `validate_sphere_face` is topology-agnostic and states no rim rule to propagate. Pins `crates/kernel-v2/tests/p0019_cone_rim_sense.rs`, mutation-checked both ways. P0019 itself is HALF-converted: it now stops one stage later on `CurvedGeometryMismatch { face: FaceId(17), reason: "cone face with inner loops is outside the KV6c vocabulary" }`, because `recover.rs` anchors seam feet greedily per face and these five rims form a CYCLE — faces 0 and 2 reach PASS 2 with both anchors pinned 15° (π/12, one lattice step) apart and keep the annular form. The remedy is the SI5 spec's own: anchor per CONNECTED COMPONENT of rims-joined-by-bands, one azimuth per component. Tracked in the P0019 row of `docs/yang_tail_triage.md`; it moves minted seam feet corpus-wide, so it needs a full-corpus proof in its own cycle |
| N72 | RESOLVED (2026-10-03, P0016) | Stage 1 sizes every curved chart against ONE operand-level chord budget (`stage1_tessellate`'s `operand_chord_budget` = `curved_chord_bound`, else `ellipse_rim_chord_bound`), whose own comment names it "the operand's chord budget **as Stage 3/4 read it back**". Only the CYLINDER arms read it back (Stage 3 `chord_tol_for_curved_owner`, with the KV14 ellipse/hyperbola and M5 K11 surface-pair rungs; Stage 4 `input_curved_chord_bound`). BOTH CONE arms — Stage-3 `cone_chord_tol_for_owner` and Stage-4 `cone_chord_budget_from_owner` — instead demanded a `Curve::Circle` rim and called its absence a "producer fault", so a cone PATCH re-entering from a prior boolean, bounded by conic chains alone, STOPped on a band the operand demonstrably carried. P0016 measured it: the cone-owning operand's edge census was 2 ellipses + 6 hyperbolas + 10 segments, ZERO circles, and the Stage-3 STOP read `AmbiguousCurve { candidates: 0, matched: 0 }` — not an ambiguity (`ssi_rs::intersect` was never reached) and not §4.3.3's Case IV either, which is a disposition for a solve that RAN ("if there is no solution in one of the two parametric domains …", `refs/text/yang2025_hybrid_boolean.txt:518-537`). Fixing the Stage-3 arm alone moved the STOP one stage down to the Stage-4 twin (`LocalRefinementRequired`, probe site `cone_ellipse_budget`), where the §4.5.2 ladder could not help — `d_ε/2` and `d_ε/4` took the operand 20 → 20 → 22 triangles, because a missing band is not a resolution problem. Both arms now delegate to one single source, `owner_stage1_chord_budget`; the per-band N38 bound still wins wherever a rim Circle exists (every circle-rimmed cone case byte-identical, the multi-band gear revolve included) and the loud producer fault survives for an owner with no curved rim at all. Pins `crates/yang-rs/src/tests_unit/n71_cone_band_readback.rs`; `YANG_S3_AMBIG_PROBE` extended to all four producers of that one error text, without which a `{0,0}` cannot be localized at all |
| N74 | OPEN as a capability but with **NO corpus customer** — P0020 WITHDRAWN 2026-10-03 (night, later): its contact encloses EXACTLY zero chart area (a nested doubled polyline — a SLIT into ONE region, `[holed-dup-census]` `inner sub-loop 2/4 edges area2=0e0` vs `outer … 1.7395573469680094e-2`), so there is no second SHEET for §0b to split, and its 4-valent edges are MINTED inside Stage 4 (0 over-2 at `s4-entry` AND `after-reloc`) rather than handed over like F0060's 14. That is **N78**, and P0020 CONVERTS under N78's placement fix. §0b stands as the remediation for a genuine two-region pinch (non-zero inner area), which no corpus case exhibits. Original claim (2026-10-03 night) | The Stage-4 `(4a2)` pass `split_pinch_vertices` correctly gives each SHEET of a self-touching boundary its own mesh vertex at the shared position (spec §0a, the 4-valent edge pinch certified by the `2 x (A, face) + 2 x (B, face)` attribution-plus-orientation signature, no tolerance involved), but Stage 6 emits output vertices 1:1 with `mesh.verts` and walks patch boundaries, so BOTH sheets land in the SAME output face: the emitted B-Rep face loop visits one position twice through two distinct vertices. kernel-v2's 2-manifold face model cannot carry that, and the next boolean's Stage-1 chart cannot triangulate it (the domain is two closed regions meeting at a point, and the zero-width slit between them carries boundary chains the neighbouring faces also use). Spec §0b already named this as the next increment ("the split sheets have to become separate FACES with their own edges and loops") and §0c recorded the render-side twin as a known fragility with no corpus case; **P0020 is the B-Rep-side corpus case**. Measured there: a cylinder lateral pinched at two contacts of 2.507e-6 and 6.155e-6, i.e. 25x and 62x the paper's single distance tolerance d_p = 1e-7 (`refs/text/yang2025_hybrid_boolean.txt:745-748`), so this is capability and NOT tolerance: a sub-resolution refusal in the edge-pinch arm was written, measured and reverted (it does not fire), the emitted mesh carries ZERO sub-d_p edges at every checkpoint, and KV15b's shortest Sec-4.3 candidate segment is 2.115e-7, above its own band. New instruments kept: `YANG_COINCIDENT_PROBE` (per-checkpoint census of distinct mesh vertices at bit-identical positions and of sub-d_p edges), `YANG_HOLED_DUP_PROBE`, `YANG_KV9_TWIN_PROBE`, `YANG_KV15B_PROBE`, plus pinch-edge LENGTHS on `YANG_EDGE_PINCH_PROBE` and Stage-4 ENTRY positions on `YANG_I1D_RELOC_PROBE` |
| N75 | RESOLVED (2026-10-03 evening UTC, P0021: the finite-extent Case-III ladder is always-on — `YANG_172_EXTENT=0|off` kill switch; corpus 321C/0W/10E/5EE/0T over 336, one move, zero regressions; the meta's χ adjudication via the sidecar still owed) | the Case-III graze depth was read at the INFINITE axes' common perpendicular, off both faces (§N75 below) |
| N76 | RESOLVED (2026-10-03 night, P0017) | A boolean OUTPUT face loop could traverse ONE `SurfacePair` intersection curve TWICE, and nothing detected it. kernel-v2's render CDT then refused the chart ring one crate later, blaming itself (`ring rejected by CDT (degenerate/self-intersecting)`) for geometry the loop had declared. Measured on P0017's `FaceId(28)`, a cone sliver: its loop is `Arc(136) + SurfacePair(137) + SurfacePair(138)` where 137 and 138 carry the SAME `{Cylinder r = 8.322345964738464e-4 axis +ŷ, Cone α = 0.8757228702119423 axis +x̂}` pair, field for field. On the cone's upper nappe that pair curve is a single-valued graph `h₊(θ)` — substituting the cone's own `(θ, h)` parametrization into the cylinder gives `(A + h)² + (B + h·tanα·cos(θ − φ))² = R²`, whose other root sits at `h₋ ≈ −7.03e-4`, the FAR nappe, 1.06e-3 away — and the two half-edges' spans are `[0.1420979, 0.2999498]` and `[0, 0.2999498]`: the second CONTAINS the first. The excursion `node3 → node5 → node3` is a ZERO-WIDTH spur pointing OUT of the material (`h₊(θ) − h_arc` has EXACT zeros at both of the rim arc's endpoints and dips to −5.0010e-7 between them, so the face's material region is the LENS between rim and curve, chart area ≈ 7.3e-8 — independently confirming N71's `+7.175427296555491e-8` sign). NOT a chord artifact: all nine ring points lie on the cone to machine precision (cone residual 0, −1.08e-19, at worst 6.93e-16) and the arc's chart image is exactly straight, so the ring's four proper self-crossings (`1–2 × 7–8`, `3–4 × 6–7`, `3–4 × 7–8`, `4–5 × 6–7`) are in the declared geometry and NO density removes them — measured in debug, forced rim N = 35 passes, N = 50 fails DIFFERENTLY (`reassembled output would be non-2-manifold`), N = 66/71/100/200 pass: a resolution lottery, not a convergence, so no §4.5.2 ladder may be driven off it. The crate already removed the STRAIGHT twin of this shape — `BRep::normalized_without_backtrack_spikes` (task #146, F0064) merges a consecutive `LineSegment` pair that is collinear AND reverses — but only on the INPUT operands, and its collinearity has to be MEASURED because `Curve::LineSegment`'s `PartialEq` is kind-only. A curved pair needs neither: `e1.curve == e2.curve` on a `SurfacePair` already means ONE curve, and the curve's tangent at the shared vertex is exact, `T = n̂_a × n̂_b` from `surface_distance_and_normal` (the same unit normals `relocate_onto_implicit_pair` Newtons on; `|n̂_a × n̂_b|² = sin²θ` is that operator's own `det`, reused with its `MIN_FEATURE_SIZE²` rank floor — no new constant). Two arcs of one smooth curve leaving `v` take either OPPOSITE tangent directions (a plain split, kept) or the SAME one (a double cover, merged), so the discriminant is the sign of `((v−a)·T)·((b−v)·T)`; measured at P0017's node 5 the two chord cosines are 0.998741 and 0.995439. `BRep::normalize_output_curve_backtracks` runs at the end of `boolean_once` on every path, rewriting LOOPS and the EDGE table only (the mesh, tessellation map and both attribution maps are the boolean's result, not a tessellation of this topology). Both covering uses merge to the same undirected edge — `FaceId(28)`'s loop and the cut cylinder's `LoopId(30)`, which carries the mirror spur — and twin pairing in `from_yang_brep` is keyed on `(vertex pair, CurveKey)`, never on edge index, so the output stays boundary-conformal. `FaceId(28)` becomes the exactly-correct two-edge LENS; `from_yang_brep`'s existing `lens_bigon` arm admits it (two non-`Seg` edges on DISTINCT curves), and the three mirrored developable `loop with fewer than 3 edges` walls (`tessellate/developable.rs`, `validate/faces.rs`, `validate/faces/cone.rs` — moved together so no twin is silenced) go to `< 2`, which N71 is what made measurable there (a bigon's vertices-only shoelace is identically 0; its canonical chart polygon is not). Fails closed at a tangency, on an axis, on an off-tangent chord, and when the pair IS the whole loop. Pins: `crates/yang-rs/src/brep.rs` `n76_curve_backtrack_tests` (five — the double cover with its measured cosines, the plain split that must NOT merge, the loop-level merge to the lens plus its fixpoint, the two fail-closed arms, the whole-loop spur) and the end-to-end `crates/test-harness/tests/n76_output_curve_backtrack.rs`, mutation-checked: with the predicate neutered it fails with the verbatim `TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT (degenerate/self-intersecting)" }` and so does N71's cone pin. **Residue:** the rule is scoped to `Curve::SurfacePair`. `LineSegment` is out by construction (its `PartialEq` cannot establish one curve — that is the straight rule's own job) and the conic variants (`Circle`, `Ellipse`, `Parabola`, `Hyperbola`), whose `PartialEq` WOULD establish it and whose tangents are closed-form, have no measured customer; a doubled conic edge in one loop is the open extension |
| N77 | RESOLVED (2026-10-03 night, P0019; always-on since the two-gate corpus proof 324C/0W/22E/5EE/0T over 351, two moves, zero regressions — its `YANG_SEAM_COMPONENT=0|off` kill switch deleted 2026-10-16; **amended 2026-10-05**: PASS 1C had dropped the F11 rule — a minted foot now takes its reused band-neighbour's EXACT azimuth; the two off-corpus pins it had turned red, F11's tube and the gear ∪ flange, are green again — see the section's Amendment) |on` — the `full_corpus_categorized` proof and the flip to always-on-with-a-kill-switch are OWED (it moves minted seam feet, hence render phase, for every canonical band with a rim-sharing neighbour) | `recover.rs` canonicalizes a two-closed-rim cylinder/cone face into the 4-edge `[rim, seam, rim, seam]` lateral — the only two-rim form `validate_cone_face` / `validate_cylinder_face` accept — in two GREEDY PER-FACE passes in face-index order, and PASS 2 deliberately never moves an anchor an earlier face pinned. So a band reaching PASS 2 with BOTH rims already pinned at different azimuths takes the arc fallback and the face stays ANNULAR (outer loop = one rim, inner loop = the other), and the assembler refuses its own output. Nothing in the greedy order prevents that: it fires whenever the faces that DO pair INTERLEAVE with the ones that do not along a run of rim-sharing bands. Measured on P0019 (a genus-1 ring of FIVE cone bands, no planar cap anywhere): faces 1/3/4 pair at |Δaz| = 0 and pin all five rim anchors, faces 0 and 2 then see |Δaz| = 2.61799387799148686e-1 rad = **π/12 exactly**, one whole Stage-1 lattice step and not noise, and the subtract STOPs with `CurvedGeometryMismatch { face: FaceId(17), reason: "cone face with inner loops is outside the KV6c vocabulary" }` — N73's cone-rim sense derivation unmasked. The remedy is the rule the OTHER copy of this machinery already states, SI5's STEP ingest (`specs/step_import_si5_exact_analytic_ingestion.md`, "Alignment is not pairwise"): two bands sharing a full-circle rim are NECESSARILY coaxial, a shared full circle being each surface's own rim, so the constraint is per CONNECTED COMPONENT of rims-joined-by-bands — one anchor direction per component, a component with two *pinned* rims whose directions disagree being a refusal. Admissible because a closed edge's anchor is pure representation gauge (Stroud's fake edge): sliding it along its own circle changes no boundary point, and §4.4.2 restores a face from the surfaces and curves it bounds, never from a seam's phase (`refs/text/yang2025_hybrid_boolean.txt:574-605`). PASS 1C unions the rim chains of every band whose rims are verifiably coaxial with its own axis (both normals ∥ axis, both centres on one axis-parallel line; a band failing the check joins nothing and keeps the greedy path), then per component fixes ONE seam DIRECTION — a frame-free unit radial vector, not an azimuth, because the bands of one component may report their axis with EITHER sign (P0019's five cones alternate ±ẑ) — from, in order, a PINNED rim, an already-anchored COAXIAL lateral (keeping PASS 2's C0117 phase coherence), the component's FIRST NATURAL SEAM (the lowest-face-index band with an azimuth-aligned retained pair, so a band PASS 1 would have paired keeps its own feet exactly), else that scan's smallest-|Δaz| vertex; anchors every rim there (existing vertex within `band`, else the exact minted `c + r·dir`); and VERIFIES each band's two feet are one ruling to the validator's own `cyl-seam-not-ruling` bound 1e-12 (F11), a band that still disagrees being refused to the arc fallback — recovery has no error channel by design (P9), so that refusal is loud one layer down where `validate_*_face` names the face, and `KV2_RECOVER_PROBE` prints the offset and component either way. On P0019 all five bands seam at offsets 0, 3.642e-17, 3.642e-17, 2.888e-17, 1.272e-17 and the case lands SUPPORTED_CORRECT in 0.3 s; oracles adjudicated by the exact-membership lattice (components 2, boundary_chi 2 = the ring's 0 plus a χ-2 body, two bodies; 1024-cell two-phase mean 1.2168660e0 vs the kernel's 1.214852e0 = rel −1.66e-3), `euler_target` hand-adjudicated to **0** (the χ oracle reads the MAIN body only and Main IS the genus-1 ring: V 355 − E 1065 + F 710 = 0), `derived_meta` cleared. Pins `crates/kernel-v2/tests/n77_component_seam_anchoring.rs` — a 4-band all-oblique external-axis ring (RED→GREEN, the verbatim wall off, one ring and the closed-form Pappus volume on) and the barrel washer (a rim CHAIN: same V/E/F/R census and volume to 1e-9, deliberately NOT bitwise, since the component rule picks a different representational azimuth and minted feet DO move) — mutation-checked both ways. Recorded on the way: `yang_rs::BRep::new` REFUSES the annular band as INPUT ("cone periodic strip (2 encircling rims) not yet supported") while Stage 5 EMITS it; with component anchoring on every band reaching kernel-v2 is seamed, so that asymmetry has no customer left |
| N78 | RESOLVED (2026-10-03 night, P0020; the edge-pinch arm reads its §0a certificate at Stage-4 ENTRY only, always-on since the two-gate corpus proof 324C/0W/22E/5EE/0T over 351 — its `YANG_EDGE_PINCH_ENTRY_ONLY=0|off` kill switch deleted 2026-10-16; the §4.5.3 collapse still minting an over-2 edge is its second remediation, no customer) | the edge-pinch split ran at a second site where the pinch was Stage 4's own (§N78 below) |
| N79 | RESOLVED (2026-10-04, `error_oct4.waffle`) | Stage 0 welded a near-coplanar pair's VERTICES onto the shared plane but left face B's stored plane and rim circle on its own (row added 2026-10-17, matrix L-3) |
| N80 | RESOLVED (2026-12-10: wired, `boolean::CLASSIFY_AFTER_UPDATE` = `true`; corpus 359C / 0W / 10E / 5EE, F0055 the owner's named dip; found 2026-10-16, matrix O-1) | Inside/outside classification runs BEFORE §4.3 optimization and §4.4.1 updating, on the raw arrangement — the paper trims both meshes, then classifies (`:574-579`) |
| N81 | OPEN (2026-10-16, matrix O-2; 2026-11-26: the §4.3.3 removal censused — made ahead of the §4.5.3 sweep, by the same-point class merge (N55) and N47 weld behind it, and no longer by the sub-τ collapse; the sweep takes a third of the Fig. 11(b) pairs; since 2026-11-28 the same-point classes are merged right after the relocation, so §4.3.3's removal is made ahead of §4.5.3 for 334 of 367 corpus merges (the junction-twin collapse is deleted, N121; the moved × minted weld is deleted too, its pairs — points at one position on one intersection loop that no mesh edge joins — being classes now, N55; and the weld's call after the sweep is deleted, N47 RESOLVED — points 1e-9 to 1e-7 apart are removed by the sub-resolution collapse alone, N56; the beyond-corner collapse is deleted, N112 RESOLVED; since 2026-11-29 the removal at the model tolerance is made in Stage 4 right after the class merge, ahead of the sweep and the update, N56 — so between the relocation and the §4.5.3 sweep run §4.3.3's two removals and nothing else; since 2026-11-30 the §4.3.4 refinement is made in Stage 4 ahead of the update, as a split of every mesh edge on a circle or an ellipse with no limit on its points, `stage4_correct/refine.rs` — the construct pass's own refinement, left with no conic to refine, is deleted, spec §8.23; a parabola, hyperbola or degree-4 edge is not refined; one sweep line lost, C0056 motion 0, to the render tessellation of a tangent contact, spec §8.22); since 2026-11-28 the §4.5.3 sweep walks each curve as a chain of patch-boundary edges and no patch's boundary loop — a patch folded by a reversal no longer stops the correction — and takes the paper's angle band at every site on one planar conic, walking each chain of intersection edges the way its tangent `n_A × n_B` points (N29); 2026-10-28/30: Stage-5 `decimate_intersection_runs` deleted and re-sited to §4.4.1 `stage4_chain_decimate::decimate_patch_chains_441` with forward §4.3.4 endpoint subdivision, operand-anchored closed loops, `DecimateStats` census + loud `ChainDecimateError`, and `N105` class-(b) elision (the `Surface::Sphere` skip retired 2026-11-20: the whole-patch rebuild runs on the parameter-domain chart of every surface, N122); `stage5_seam_merge` conic runs are cut with no rule that reads a vertex index — open and operand-anchored closed runs since 2026-10-28, a closed circle with no operand vertex since 2026-12-05 (its first point by position); pre-CDT 2D relabelling and construct/fold-merge consolidation remain) | Within Stage 4 the §4.3 removals and the Case-IV rule-out run after §4.5.3 and §4.4.1; §4.4.1 runs in three places |
| N82 | OPEN (2026-10-16, matrix O-3; 2026-10-27 F4 Step 2b: `cyl_cyl_tangent_points` closed form retired in favor of §4.3 Newton `discover_operand_pair_tangent_points_newton`, Stage-1 ruling splice remains under F2; 2026-11-28: a mint carries no plane data to Stage 4 — the collapse that read it is deleted, N112 — and reaches it as one of a set of positions; 2026-12-05: each producer measured off alone — each has one corpus customer, `F0059` / `P0029` / `C0043`, and two change moved builds quietly) | Exact junction vertices are minted at Stage 1 (rim-junction insertion, P3a, tangent ruling splice), before the arrangement |
| N83 | OPEN (2026-10-16, matrix O-4; amended 2026-11-22) | §4.5.4 detection reads the EMITTED B-Rep, not the updated mesh; T3b/T3c skip cone, sphere, torus and axis-wrapping loops. Since 2026-11-22 T3c also reads a loop that folds back over itself along one curve (`output_loop_spurs`), on every face type |
| N84 | OPEN (2026-10-16, matrix O-5; relocation phase collects since 2026-12-10) | Failure collection stops at the first fire: the 16 relocation stops now collect (F3 L2); the curve-typing, audit and later-stage stops still end Stage 4 |
| N85 | **RESOLVED 2026-12-30** (one operand-level `d_ε = 10⁻² · d` of the model's AABB, read by Stage 1 and by every Stage 3 / 4 / 6 readback; corpus `359C / 0W / 10E / 5EE / 0T`, `F0064` the named dip against F3's §4.5.2 loop; the four losses of the 2026-10-27 trial hold; spec `yang_41_deps_from_bbox.md` §6) | d_ε is scaled per operand by its circle-rim AABB, not the B-Rep model's AABB (`:391-395`) |
| N86 | OPEN (2026-10-16, matrix U-2; measured 2026-12-05: acts in 24 corpus cases) | Stage 0 carries its own Fig-11 mesh-updating subsystem (`stage0/reloc.rs`, ~2.4k production lines) |
| N87 | **RESOLVED 2026-11-13** (both transits deleted; an out-of-domain boundary or corner junction is detected and answered by the §4.5.2 loop) | The crease and corner transits applied §4.5.1 to the boundary / corner points the paper sends to §4.5.2 (`:635-657`) |
| N88 | OPEN (2026-10-16, matrix U-4; amended 2026-11-13) | Stage-1 mechanisms that read other patches: the chart-crossing re-run and the P0008 chord split (the cylinder-pair and thin-band folds deleted 2026-11-13) |
| N89 | OPEN (2026-10-16, matrix U-5; item 3 RESOLVED 2026-10-24, REOPENED 2026-10-27, RE-RESOLVED 2026-10-27 with sweep-level pins; item 4 RESOLVED 2026-10-27; item 5 → N103 PROPOSED 2026-10-27; item 1 censused 2026-11-25: it stays — its operand-self twins are a Stage-1 defect, F5b; item 7 threshold RULED by the owner 2026-11-25: same point within roundoff, `TAU_WORK·(1+scale)`; mechanism open; 2026-11-26: the classes are three paper statements; the line pinch RULED and the classes merged order-free before the update — item 1's first population has left the sub-τ collapse, whose Stage-4 site now takes nothing on corpus or sweep) | Six smaller unledgered divergences (sub-TAU_WORK edge collapse, T6 floor, ~~Parabola/Hyperbola reversal gap~~ RESOLVED 2026-10-27, ~~Stage-0 ellipse wall~~ RESOLVED 2026-10-27, ~~coincident-cylinder Stage 0~~ → N103 PROPOSED 2026-10-27, overtake arms, Fig-11(b) threshold, BVH broad phase) |
| N90 | OPEN (2026-10-16, matrix M-2; 2026-10-23: cone ∩ plane interior failures RECORDED and repaired from the bounds' midpoint by `s451_plan_repairs`; 2026-12-28: the midpoint restart on every surface pair; 2026-12-30: truncation at C_b, continuation on S1 and q1/q2 WIRED; the seating reads its window from the mesh — a crossing on a crease vertex, a strip that reaches the crease at a vertex, a first row thinner than the arc — and declines only a continued point outside S1's triangles; one planner for both collections of failures, on every surface pair; a region that declines goes to §4.5.2 on its own) | §4.5.1 for INTERIOR points: two readings unsigned |
| N91 | OPEN (2026-10-16, matrix M-3; 2026-10-27 F4 Steps 2–4: §4.3 tangency-point Newton, Stage-1 `cyl_cyl_tangent_points` retirement, `GaussMap` admission + Bajaj small-loop tracing + §4.3.4 midpoint refinement + §4.4.1 / Fig. 11(c) local chart CDT, exact Fig. 10(c) barycenter seeding, and `:502-506` L curve-redundancy removal landed) | Tangent points, small loops and sub-band contacts: all §4.2.2/§4.3 tangency & interior small-loop mechanisms (`stage4_tangency.rs`, `gauss_map.rs`, `stage4_small_loop.rs`, `C0116`) landed; non-cylinder 0D tangent mesh insertion (`N82`), post-collapse single-survivor census (`N81`), and external 0D solid kiss policy (`C0107`–`C0109`) remain open |
| N92 | **RESOLVED** (2026-10-27, roadmap F4 Step 3; folded into N91 from parked branch `agy/f4-n92-gaussmap` `1519f6ed`) | Closed-form conservative `GaussMap` (`crates/yang-rs/src/gauss_map.rs`, all 5 analytic surfaces) is wired in its §4.2.2 (`:440-446` R, Fig. 10(b) `:489-491` L) role as the admission test for `< 2d_ε` non-crossing small-loop / tangency candidate areas (`stage4_small_loop.rs`, `stage4_tangency.rs`) with zero trim-boundary exemption (`C0116` admitted unconditionally; orthogonal proximity pruned); Bézier Theorem 4.1 remains out of scope under D14 |
| N93 | OPEN (2026-10-16, matrix M-6; 2026-10-27: Stage-1 `d(T)` (`BRep::tri_dt`) + loud `DtError` certificate check LIVE; inner Theorem A.2 `ω + d < d_ε` subdivision open under F5 item 3 / N5 / N61; 2026-12-30: the A.2 test and the uniform level built in `param_surface`, wired for cylinder and cone chart faces 2026-12-31, whose grid cells pass it by construction; the structured families, spheres and tori wait on increments 3–4) | Stage 1 computes and checks `d(T)` per triangle (`BRep::tri_dt`), while inner `≤ d_ε` certification awaits Theorem A.2 sub-patch subdivision |
| N94 | PROPOSED (2026-10-16, matrix M-7; its pairing with a D14 analytic-only signature lapsed 2026-10-27 — re-adjudicated with F5's generic surface interface) | Boundary curves are restored as 3D analytic curves; no parametric-domain p-curves (`:581-594`) |
| N95 | **RESOLVED** (2026-10-17, found and fixed the same day; corpus 350C / 0W / 19E / 5EE / 0T, R0044 TIMEOUT → CORRECT, zero drift) | cherchi-rs Stage-2 detection and input prep departed from the Cherchi 2020 reference in COMPLEXITY: an O(n²) broad phase, every shared-vertex / shared-edge neighbour pair reported (the reference reports only `INTERSECT`), and two O(n²) linear interners where the reference hashes |
| N96 | **RESOLVED** (2026-10-18, found and fixed the same day; corpus 353C / 0W / 16E / 5EE / 0T, P0005 / P0020 / R0070 ERROR → CORRECT, zero drift) | The §4.5 domain certificate (T2) tested a crossing of a curved crease on its WHOLE circle / conic, not on the edge's arc — steps crossing a flank plane centimetres from a millimetre arc fired as leaving the face |
| N97 | **RESOLVED** (2026-10-22, found and fixed the same day; corpus 356C / 0W / 13E / 5EE / 0T, R0049 / P0015 / P0029 ERROR → CORRECT, zero drift) | The cone ∩ plane relocation slid a vertex along its cone GENERATOR (azimuth kept) instead of taking §4.3.2's closest point on L_k = P_A ∩ P_B — unbounded slip along the section as the generators turn parallel to the plane |
| N98 | **RESOLVED** (2026-10-27) | Stage-0 coplanar scan bounded ellipse-arc loops by their arc ENDPOINTS only (`boolean/coplanar_scan.rs:184-205` expanded `Curve::Circle` alone); fixed uniformly via `geom::curve_aabb` across all `Curve` variants (`geom.rs:693`, called at `boolean/coplanar_scan.rs:193-198`), pinned by `coplanar_scan.rs::tests::n98_scan_near_coplanar_pairs_ellipse_arc_bulge_only_partner` and `f6_ellipse_coplanar.rs::n98_coplanar_partner_in_ellipse_arc_bulge_only_is_paired_by_stage0` |
| N99 | **RESOLVED** (2026-10-27; certified Attene/FPG edge-diff filter `DELTA_CROSS * max_diff^2 + SUBNORMAL_GUARD` + doubled `2 * eps_n` margin + exact fallback + debug nonzero-normal assert; pinned by `n99_tc1_*` in `predicates/orientation.rs`) | cherchi-rs `max_component_filtered` (`predicates/orientation.rs:82-108`) picks a projection axis with an f64 filter on RAW coordinates and one-eps margin: for a few-ULP sliver it returns an axis along which the exact normal is zero (reproduced with exact rationals); reached via `triangle_plane` (`soup.rs:395-400`, `:901`) |
| N100 | OPEN (2026-10-27, literature check; each item reviewer-confirmed as a code path, none yet tied to a measured case — each needs a corpus census before it is called WRONG) | Eight unledgered possible silent paths (zero-distance pair skip, no-witness single-candidate curve select, recover chord bail, by-edges outer cycle on sphere/torus, transit kept on an undetermined crease side, SurfacePair creases outside T2, Hyperbola/SurfacePair chains deaf to `edge_refine`, release-active Cherchi env switches) |
| N101 | **RESOLVED** (2026-10-27, UL-02, reviewer-reproduced silent-wrong fixed and pinned) | `cherchi-rs` `perturb_ray_and_find_inters_tri` (`labeling/inside_out.rs`) tried only the C++ reference's fixed 8 single-ULP `nextafter` offsets; when a ray hit a foreign vertex whose spokes sat at exact multiples of 45° and `ray.v1`'s two off-axis coordinates had equal ULP, all 8 perturbed rays landed on spoke planes (`Sign::Zero`), returning `None` and silently dropping a true crossing as a graze (an inside patch kept `outside`, missed by `refute_inner_label_by_input_bounds`). Now expands `p∞` through primitive coprime `(da, db)` Chebyshev shells (`s = 1..=8`, preserving the 8 C++ offsets first) plus equiscaled ULP shells for mixed-binade / subnormal off-axis coordinates, and routes any forward (`t > 0`) full-disk vertex/edge crossing that still exhausts `f64` perturbation (certified by exact `orient2d` S¹/half-plane coverage) to `rational_ray_inner_label` |
| N102 | **RESOLVED** (2026-10-27, UL-06, fixed and pinned) | `cherchi-rs` `find_ray_endpoints`'s generated-ray branch (`labeling/inside_out.rs`) never called `ray_grazes_foreign_input` (N69 covered the explicit-ray ladder only), so an all-border / implicit patch could still emit a generated ray lying in a foreign input's face plane; the generated-ray loop now runs `ray_grazes_foreign_input` under `graze_aware` and falls through via `NoExplicitRayOrigin` to `rational_ray_inner_label` when every generated candidate grazes |
| N103 | OPEN (2026-10-27, user decision: extension accepted in principle, implementation to be unified with planar Stage 0 — low priority, roadmap F6) | Extension of §4.5.5 to a coincident surface pair the paper does not name: coincident cylinders (`stage0/cylinder.rs`, `boolean.rs` PR-5/PR-6, `stage3_ssi.rs`); paper names coplanar planes only (`:718-732`) |
| N104 | OPEN (2026-10-30; output typed at emission by the N60 amendment, Stage-3 type still missing) | Stage 3 leaves two A×B edge families untyped — the perpendicular torus × plane section (`torus_plane_is_perpendicular_section`) and an A×B curve on a Stage-0 overlay face attributed to one input; Stage 5 types them from the owner surfaces (R0015, R0026, R0050) |
| N105 | OPEN (2026-10-30; tracked under N80/N81 rule-out cleanup) | Class-(b) straight operand-edge subdivision vertex elision in `stage4_chain_decimate::decimate_patch_chains_441` (`TAU_WORK·(1+scale)` collinearity within `l < d_p·10³`) — elides non-intersection valence-2 split vertices left on straight operand edges after ruled-out crossings (R0085); no paper §4.3.4/§4.4.1 counterpart |
| N106 | OPEN (2026-10-31; F2) | The §4.4.1 update REFUSES a curved patch CDT whose certified max d(T) exceeds min(old max, d_ε) (I2d `ChordDegradation`, with an I2e seed-grid retry); the paper refuses nothing — a boundary triangle's d(T) IS its error bound d_ε(T) (§4.1.2 `:357-378`), "recalculated" after the trim (`:566-571`) |
| N107 | OPEN (2026-11-14; F5a) | The §4.3 domain test on an intersection curve's interior (trigger T9, `stage4_correct::curve_domain_postcondition`) is a one-sided certificate read from each face's Stage-1 mesh and creases, not membership in the face's trimmed parameter domain (§4.3.3 `:528-532`, §4.3.4 `:579-583`); it answers with §4.5.2 only, never §4.5.1's continuation across the boundary (Fig. 12, `:626-637`) |
| N108 | OPEN (2026-11-15; F6) | A coplanar pair of two discs whose rims CROSS gets no §4.5.5 overlay: Stage 0 hands both caps to the arrangement as their own Stage-1 fans and relies on the triangles being exactly coplanar (`stage0/disc_pair.rs` `build_disc_disc_containment`, the crossing branch). The paper builds identical meshes on the overlap because discretization does not keep coplanarity (`:718-731`). Holds on an axis-aligned plane; F0094 moved rigidly comes back as two bodies |
| N109 | OPEN (2026-11-17; F5b, F2, F4) | Vertex parameter coordinates (F5a, `param_surface/carried.rs`) come from the closed-form inverse `AnalyticInverse::inverse` — Stage-1 and Stage-0 vertices on their faces, and every vertex Stage 4/5 moves or appends — not from Stage 1's sampled (u, v) (§4.1 `:371-374`); §4.2.3's barycentric step (`:510-519`) interpolates from them. Exact for the analytic instances; a B-spline has no closed-form inverse |
| N110 | OPEN (2026-11-17; F3) | Stage 6 `envelope_prepass` (`stage5_envelope.rs`) classifies osculating cylinder bands by plane half-space signs, rewrites cycles without updating mesh triangles, and emits `env_extra_faces` no kept mesh patch produced (§4.4.2 `:583-596` finds faces from triangles only; §4.5.2/§4.5.4 refine instead) |
| N111 | **RESOLVED 2026-12-05** (the cylinder arm DELETED, roadmap F2: off, no corpus category and no rotation-sweep status moved, and no yang-rs or kernel-v2 test changed; `C0044` and `C0048` keep the rim circle between two stacked cylinders) | `merge_same_plane_patches` also merged coaxial same-sense CYLINDER patches across original B-Rep edges by `TAU_WORK` geometry match (`SurfKey::Cyl`), dropping seam curves §4.4.2 keeps (`:586-590`) |
| N112 | **RESOLVED 2026-11-28** (the collapse DELETED, roadmap F2: 427 of its 454 corpus collapses took a point of the mesh intersection that was past the mint's plane before it was relocated — in the three largest cases a point of the curve inside its face, between two junctions — and its test read the boolean operation; the other 27 are steps that left their face, which the §4.5.3 sweep removes as reversed points or the §4.5.2 loop refines; with it off every corpus result and every rotation-sweep status is the same) | `trim_beyond_corner_phantoms` (Stage 4) edge-collapsed relocated vertices past a corner onto Stage-1 minted junctions, instead of §4.3's domain rule-out or §4.5.2 refinement (`:528-532`, `:635-677`) |
| N113 | **RESOLVED 2026-11-21** (run absorption, group absorption and corner re-homing DELETED, roadmap F2: six measured builds applied them and each emits a bit-identical body without them) | `run_absorption_attempt` (Stage 5 fold-merge; I13d run / I13e group absorption, then `rehome_attempt`) rebuilt fans around boundary folds left by relocate-in-place; the paper updates each patch by one parameter-domain CDT (§4.4.1 `:557-563`) |
| N114 | OPEN (2026-11-17; F2, F1, F7) | I6.5 collapsed-wedge dedup (`boolean.rs` `wedge_seen` / `wedge_reject_reason`) drops a duplicate welded post-flip triangle instead of `NonManifoldInput`; the paper has no post-keep dedup (F0016 depends on it with P3a on) |
| N115 | OPEN (2026-11-17; F2, F6) | Stage 0 amendment-2 fold-revert (`stage0/mod.rs`, `nary.rs`, `settle_rim_chain_order`) moves exact on-curve mints back OFF the curve onto chords when a flip would invert an overlay triangle; §4.5.5 overlays before discretization (`:724-729`) |
| N116 | OPEN (2026-11-17; F5b) | Stage-1 override validation accepts circle and ellipse overrides up to the chord sagitta inside the curve (circle `sagitta`, ellipse `rho_sagitta`), admitting Stage-0 off-curve reverts; N27 covers slot merging, not this widening |
| N117 | OPEN (2026-11-17; F6, F7) | Stage 0 `cluster_frame_coords_rim_aware` snaps loop coordinates per axis within `band.min(1e-9·scale)` before the overlay and writes matched corners back into solid B (`weld_shared_corners`); §4.5.5 shares exact boundaries before discretization |
| N118 | OPEN (2026-11-17; F6, F2) | 1×1 Stage 0 `absorbable_sub_band_lifts` absorbs unminted vertices within `TAU_WORK·(1+uv_scale)` of a mint into its `CollapseGroups` for atomic fold-revert (F0067, R0050); `nary.rs` omits it |
| N119 | OPEN (2026-11-17; F2, F1, F7) | I6.6 `cancel_subresolution_pleats` (`boolean.rs`) deletes an opposite-winding twin pair of kept triangles with no `f64` area before the I6 `NonManifoldInput` guard (R0049, R0019); the paper keeps implicit points, so the twins never exist (`:510-516`) |
| N120 | OPEN (2026-11-17; F5a, F2, F7) | Post-Stage-2 near-welds before `keep_set`: KV10 (all-planar pairs) and KV15 (planar-only vertices of mixed pairs) weld vertices within `TAU_WORK·(1+scale)` to reconcile `f64` rounding of implicit points (matrix 4.2-22); PR-6 is N103, `weld_lpi_pencils` N70 |
| N121 | **RESOLVED 2026-11-28** (the junction-twin collapse DELETED, roadmap F2: on the corpus it merged the point-pinch copies the Stage-4 entry split had just made — F0058, F0060; the entry call now separates line pinches only — and two exact twins of F0059, which the N47 weld takes) | PR-KV9 collapsed ellipse-junction vertices that relocated onto the same exact `f64` point (one curve crossing met by the chords several times); bit-exact, no band; §4.3 removes same-loop points during optimization (`:535-536`) |
| N122 | OPEN (2026-11-18; F2 — the update's one chart since 2026-11-20; a torus with holes in it is charted as its whole domain, and the fan rebuilds run on it, since 2026-12-05) | The §4.4.1 domain chart supplies the seam and degenerate edges our faces lack: a patch that wraps a period is cut along a chosen seam (both periods: along one circle of each family), an apex or pole inside a patch is a degenerate polygon edge whose double-degenerate CDT triangles are dropped, and the CDT's Delaunay criterion runs in the chart scaled to arc length at the patch centre; the paper's NURBS faces carry seams and degenerate edges in the face loop (`:560-561`) |
| N123 | OPEN (2026-12-05; F6 — found by the F2 review of the patch merge, audit 4.4-21) | `merge_same_plane_patches` joins edge-adjacent patches on one plane across original B-Rep boundary edges and emits them as one face, dropping the boundary curve §4.4.2 keeps (`:586-590`); off, the corpus holds and 13 rotation-sweep lines are lost (`R0015`, `R0079`, `R0021`, `R0023`, `C0043`), one of them quietly |
| N124 | OPEN (2026-12-22; F3 L2b — found reading R0081 moved rigidly; the freeze was the audit's unledgered "pre-scan `exact_junctions`" line) | Before Stage 4 builds its curve maps, a vertex on three or more distinct surfaces and within the roundoff band of every one is frozen: it enters no curve map, no junction map and no audit. The paper optimizes point pairs of two surfaces and collects those that "cannot converge to a distance of 0" (`:641-642`); it has no such pre-check. Until 2026-12-22 the check read a cone's radial residual, which is the distance times sec α, against the distance band, and refused vertices 5e-15 … 1.2e-12 from near-flat cones (888 readings in seven sweep cases); it reads the distance now, and R0081 under motion 1 converts |
| N125 | OPEN — UNSIGNED readings (2026-12-31; F5b item 3, `specs/yang_f5b_stage1_one_cdt_per_face.md` §7) | Where §4.1.1–§4.1.2 are silent, the Stage-1 face mesher took a reading without the owner's: the base partition is spans of a quarter turn from the pinned frame's u = 0; the "rectangular u-v domain" of a trimmed cylinder or cone face is the bounding rectangle of its loops; both directions are split together, one level per face; every node goes into one triangulation with the boundary, and a triangle of nodes from more than one cell carries its own d(T); a node within a quarter of a cell of a chord, or beyond a chord as the surface sees it, is left out; a loop of one closed edge takes the direction its face needs, and an edge a face's list passes twice is a seam inside it |
| #137 diag | HISTORICAL | #137 (2026-07-15): C0065/R0074 — the torus∩plane solver EXISTS and RUNS; the blocker is mesh RESOLUTION nea… |
| #137 diag 2 | HISTORICAL | #137 (2026-07-15, follow-up): resolution ALONE is not the fix — it flips the loud STOP into a silent-wrong … |

**OPEN count (2026-12-31 — N39 and N45 RESOLVED: an intersection edge is typed after its points converge, at Stage 3 and at the Stage-4 line relocation, so the cone∩plane band factor and the line position tie-break have no reader; `scripts/faithfulness_score.sh` counts 37 OPEN + 33 DELEGATED + 2 PROPOSED = 72 items of paper-compliance debt. 2026-12-22 — N124 added: the pre-scan exactness freeze, unledgered until now; N80 RESOLVED 2026-12-10 is counted): 37 standing + 36 DELEGATED + 2 PROPOSED (N64, N94) = 75 items of paper-compliance debt. 2026-12-05 — N111 RESOLVED: the cylinder arm of the patch merge deleted; N123 added: its plane arm, unledgered until now, with F6 as its remediation): 37 standing + 36 DELEGATED + 2 PROPOSED (N64, N94) = 75 items of paper-compliance debt (N56 counts as standing since the owner signed its band on 2026-11-30). 2026-11-28, later still (N112 RESOLVED: the beyond-corner collapse deleted, F2): 36 standing + 37 DELEGATED + 2 PROPOSED (N64, N94) = 75 items. Earlier 2026-11-28 (N47 RESOLVED: the coincident relocated-vertex weld deleted, F2): 37 standing + 37 DELEGATED + 2 PROPOSED (N64, N94) = 76 items of paper-compliance debt. Earlier 2026-11-28 (N121 RESOLVED: the PR-KV9 junction-twin collapse deleted, F2): 37 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 77 items of paper-compliance debt. Earlier 2026-11-21 (N113 RESOLVED: run absorption, group absorption and corner re-homing deleted, F2): 38 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 78 items of paper-compliance debt. Earlier 2026-11-18 (N122 ledgered: the §4.4.1 domain chart's seams, degenerate edges and Delaunay metric, F2 increment 2): 39 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 79 items of paper-compliance debt. Earlier 2026-11-17, later (N119–N121 ledgered: the I6.6 pleat cancellation, the KV10/KV15 post-Stage-2 near-welds, the PR-KV9 junction-twin collapse; N113, N116, N117 and N25 amended): 38 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 78 items of paper-compliance debt. Earlier 2026-11-17 (N110–N118 ledgered: nine live mechanisms the matrix re-audit found with no entry — the Stage-6 envelope prepass, the cylinder patch merge, two Stage-4/5 fold repairs, the I6.5 wedge dedup, four Stage-0 reconciliation passes): 35 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 75 items of paper-compliance debt. Earlier 2026-11-17 (N109 ledgered: vertex parameter coordinates from a closed-form inverse, F5a increment 3): 26 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 66 items of paper-compliance debt. Earlier 2026-11-15 (N108 ledgered: a crossing disc pair has no §4.5.5 overlay): 25 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 65 items of paper-compliance debt. Earlier 2026-11-14 (N107 ledgered with the T9 curve-domain certificate): 24 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt. Earlier 2026-11-13 (N87 RESOLVED, both transits deleted): 23 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 63 items of paper-compliance debt. Earlier 2026-11-06 (F2 — N41 RESOLVED, its cancellation retired): 24 standing + 38 DELEGATED + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt. Earlier 2026-10-31 (F2 Step 2 rework — N106 ledgered): 24 standing + 39 DELEGATED + 2 PROPOSED (N64, N94) = 65 items of paper-compliance debt. Earlier 2026-10-30 (F2 Step 1 review fixes — N58 reopened, N105 ledgered): 23 standing + 39 DELEGATED + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt. Earlier 2026-10-30 (N104 ledgered — the Stage-3 typing gap behind N100 item 3's three measured cases): 21 standing + 39 DELEGATED + 2 PROPOSED (N64, N94) = 62 items of paper-compliance debt. Earlier 2026-10-27 (F4 Step 3 — N92 RESOLVED; after user sign-offs N24 PERMANENT, N103 PROPOSED → OPEN): 20 standing + 39 DELEGATED + 2 PROPOSED (N64, N94) = 61 items of paper-compliance debt. Earlier 2026-10-27 (after the user's sign-offs: N24 PERMANENT, N103 PROPOSED → OPEN): 21 standing + 39 DELEGATED + 2 PROPOSED (N64, N94) = 62 items of paper-compliance debt. Earlier 2026-10-27 (after N98 RESOLVED): 20 standing + 40 DELEGATED + 3 PROPOSED (N64, N94, N103) = 63 items of paper-compliance debt. Earlier 2026-10-27 (after N103 ledgered): 21 standing + 40 DELEGATED + 3 PROPOSED (N64, N94, N103) = 64 items of paper-compliance debt (N103 is the coincident-cylinder Stage 0 — an existing extension of §4.5.5, newly ledgered, not new code). Earlier 2026-10-27 (after N99 RESOLVED): 21 standing (the 19 below + N98, N100) + 40 DELEGATED (N13, N15, N17, N99 RESOLVED) + 2 PROPOSED (N64, N94) = 63 items of paper-compliance debt. Earlier 2026-10-27 (after the literature check): 22 standing (the 19 below + N98, N99, N100) + 40 DELEGATED (N13, N15, N17 RESOLVED) + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt. Earlier 2026-10-27 (D14 reopened by the user): 19 standing (the 18 below + D14) + 43 DELEGATED + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt (unchanged total; D14 moved DELEGATED → OPEN). At 2026-10-17: 18 standing (N2, N74; N62 and N68 reopened; N80–N93 from the compliance matrix) + 44 DELEGATED + 2 PROPOSED (N64, N94) = 64 items of paper-compliance debt. Before the matrix catch-up:** 2 standing + 44 DELEGATED + 1 PROPOSED = 47 items of paper-compliance debt (re-graded 2026-10-14 under A15.7; the DELEGATED set is N5, N9–N47, N55–N57 and D14 — N62 RESOLVED 2026-10-14 by the one §4.5.2 loop; the PROPOSED one is N64).** Pre-2026-10-14 text of this line: **OPEN count: 2** (N78 RESOLVED 2026-10-03 night; N77 is TAKEN and RESOLVED-but-GATED 2026-10-03 night — P0019 component-wise seam anchoring, flip owes a corpus run; **N78 is TAKEN, added 2026-10-03 night-later** — the edge-pinch arm runs at a SECOND site where the pinch is Stage 4's own, not the arrangement's; remediation BUILT and GATED OFF (`YANG_EDGE_PINCH_ENTRY_ONLY=1`), P0020 and its lineage both convert, flip owes a corpus run; the next free number is **N79**. N77 reserved elsewhere. N76 is TAKEN and RESOLVED 2026-10-03 night; N69 RESOLVED-pending-corpus; N74, added 2026-10-03 night — the Stage-6 pinch-sheet emission gap, netted loud at the consumer; N68 RESOLVED 2026-10-03 late night; N2 — its remit includes the §4.5.4 removal half transferred from N6 at the 2026-07-17 user-ratified closure; N60 RESOLVED 2026-08-26 — and N67, added 2026-10-03 with its remediation tracked in `specs/yang_p0013_tip_land_under_the_chord.md` §4 P3). **N69 moved OPEN → RESOLVED-pending-corpus 2026-10-03 late** — the §5 ray-graze remediation is landed always-on; what is outstanding is its `full_corpus_categorized` proof, not the capability. Capability gaps that are roadmap milestones, not deviations: M8 coplanar residue (task #130), M5 degree-4 SSI, KV6 revolve tail, #137 grazing-corner epic.

---

## OPEN deviations (temporary; remediation tracked; investigation blocked)

The live paper-compliance backlog. N2 is the §4.4.1 mesh-updating + §4.5.2 local-refinement gap (epic #169, `specs/yang_mesh_updating_epic.md`); since the 2026-07-17 N6 closure it also carries the §4.5.4 removal half (the `YANG_SELFX_PROBE` 53-case fire-list is that increment's worklist — spec `specs/yang_173_selfx_detector.md` §7).

### N69 — Cherchi 2022 §5 casts its in/out ray without checking that it crosses the other input TRANSVERSALLY (found 2026-10-03, P0023/P0024)

**Paper / reference:** Cherchi 2022 §5 step 2, `code/booleans.cpp`
`findRayEndpoints` (:504) → `pruneIntersectionsAndSortAlongRay` (:655) →
`analyzeSortedIntersections` (:741). The classification is NOT a parity
count: `analyzeSortedIntersections` takes the NEAREST hit per input label and
reads `checkTriangleOrientation` — back-face first ⇒ the patch is inside that
input. That is sound exactly when the ray CROSSES the other input's boundary
transversally.

**Implementation gap.** `find_ray_endpoints` takes the first non-border
EXPLICIT patch vertex and shoots +X, and nothing validates the resulting ray
against the other input. When the chosen origin sits on a shared edge, the
ray's supporting line IS the intersection of two of the other operand's face
planes: it is coplanar with both faces and crosses neither. The degenerate
vertex/edge-ring resolution (`perturbRayAndFindIntersTri`, the designed
handler for a ray through a vertex or an edge) then returns exactly ONE
winner, where a graze along the boundary must contribute 0 or 2. The nearest
hit's orientation reads "entering", and the entire patch is labeled inside
the other input.

**Measured (2026-10-03).** Two 10 mm cubes meeting along ONE edge, flush in
the third axis — `A = [0, 0.01]³`, `B = A + d` with `d` a full side in two
axes and zero in the third, so the pair shares one edge and nothing else, and
the faces normal to the flush axis are coplanar (Stage 0 matches 4 cross
pairs, each with ZERO-area overlap). Labels for all 12 of A's triangles come
back `inside = [false, true]` — inside B — against B's own
`inside = [false, false]`. Under the (correct) Cherchi keep-rules that makes
`Intersect` keep all 12 of A's triangles and `Union` keep only B's:

- `boolean_intersect` returns a COPY OF OPERAND A — volume
  `1.0000000000000002e-6 m³`, bit-for-bit A's own, A's centroid, A's bbox —
  where the intersection of two solids meeting in a SEGMENT has no volume at
  all;
- `boolean_union` returns ONE operand and DROPS the other.

No STOP and no warning in either case. Two of the three orientations fail;
the third's chosen origin is a corner whose +X ray misses the other operand
entirely, and it answers correctly — which is the whole character of the
defect: it is selected by the operand's VERTEX ORDER, so it is measure-zero
and fuzz-invisible (`memory` `measure_zero_capability_fuzz_invisible`).

**NOT a port divergence — the reference agrees.** The same two meshes were
run through the C++ reference `mesh_booleans` (
`CHERCHI_DUMP_LABELS`, 2026-10-03). It emits byte-identical labels — `0 | 1 | 0`
for each of A's 12 triangles, `1 |  | 1` for each of B's — and its
`intersection` output OBJ is literally operand A (8 vertices, 12 faces, A's
coordinates). So `cherchi-rs` is in exact parity with the reference and the
§5 METHOD, not the port, has no answer for a grazing ray. Recording it as a
deviation anyway is the right call: the kernel owes a correct or loud answer
regardless of what the reference does, and
`feedback_reference_oracle_invalidates_in_both_directions` is explicit that
parity with a reference is not a licence for a silent wrong.

**The remedy the paper already gestures at.** `rational_ray_inner_label`, the
exact-arithmetic fallback, ALREADY carries the concept: its
`RationalRayDegenerate` arm names the case where "all three axis rays graze
input geometry exactly", and it retries X then Y then Z. The f64 explicit
branch — which is what production takes for every well-conditioned patch —
has neither the graze test nor the retry.

### N69 remediation — LANDED 2026-10-03 (late), always-on with a kill switch

`find_ray_endpoints` (`crates/cherchi-rs/src/labeling/inside_out.rs`) is now a
LADDER rather than a single choice. Walk order is **axis-major,
origin-minor** — X, then Y, then Z, and within each axis the patch's
non-border EXPLICIT vertices in triangle order — so the FIRST candidate is
exactly the C++ choice (`+X` from the first non-border explicit vertex). A
candidate is rejected iff `ray_grazes_foreign_input` holds:

> there is a candidate triangle of a DIFFERENT input label — "different" by
> the prune's own rule (a triangle sharing an input with the patch's surface
> label is the patch's own shell), "candidate" by the prune's own exact
> `in_ray_aabb` filter, now the shared `tri_in_ray_aabb` so the two cannot
> drift — for which `orient3d(tri, ray.v0)` and `orient3d(tri, ray.v1)` are
> BOTH `Zero`.

Both-Zero means the triangle's plane contains the ray's whole supporting
line, so the ray cannot cross that triangle; it can only run in its plane.
That is a PROOF, not a tolerance: exact `orient3d`, no band, no epsilon. A
transversal ray can never satisfy it, which is the byte-neutrality argument
— every input whose first ray already crosses selects the identical ray.

The paper names the gap itself and leaves it open:
`refs/text/cherchi2022_interactive_robust_mesh_booleans.txt:470` — "Note that
the pathological cases depicted in the figure are not exhaustive. In fact,
rays may also be tangent at a (coplanar) triangle" — and again at `:481`
("there are also others (e.g. when a tangent ray is also coplanar to a
triangle)"). §5.3's classification rests on the ray CROSSING (`:473-476`),
and the `nextafter` perturbation (`:484-491`) only reconducts a vertex/edge
hit to an interior one; on a ray running along the boundary it mints exactly
one winner. The ladder's axis retry is the same shape the rational fallback
already carried for "all three axis rays graze input geometry exactly". The
generated-ray branch (cpp:525) and the rational path below it are UNCHANGED —
the ladder sits entirely inside the explicit branch, and exhausting it
produces the same `NoExplicitRayOrigin` fall-through those two already
consume.

**Gating.** `CHERCHI_GRAZE_AWARE_RAY=0|off` is a kill switch;
`=1|on` forces it on; the default (`GRAZE_AWARE_RAY_DEFAULT`) is ON. The flag
is read ONCE per `compute_inside_out` call and threaded as a parameter, so a
labeling run cannot change rule mid-flight and the suites pin BOTH settings
without touching the process environment.

**Measured on the fixture (2026-10-03 late, release).** All three
orientations, which previously split 2 wrong / 1 right, now agree:

| orientation | `Intersect` | `Union` |
|---|---|---|
| shared edge along z | `EmptyBooleanResult` | `InvalidBooleanOutput("an undirected output edge is not used by exactly two directed edges")` |
| shared edge along y | `EmptyBooleanResult` | same |
| shared edge along x | `EmptyBooleanResult` | same |

The rejected ray is named by `CHERCHI_GRAZE_PROBE`: `ray X from
(0,0.01,0.01) is coplanar with in_tri 12 label [InputId(1)] — rejected` (the
+X ray from A's corner `(0, s, s)` runs along B's `y = s ∩ z = s` edge).

**Pins.** `cherchi-rs` unit oracle #8 in `inside_out.rs`:
`n69_ray_along_a_foreign_edge_is_rejected_and_the_next_origin_is_taken`
(a fixture whose legacy +X ray grazes — asserted as a precondition — and
whose graze-aware ray does not, with the origins required to DIFFER),
`n69_all_three_axes_grazing_falls_through_to_the_rational_path` (nine
rejections ⇒ `NoExplicitRayOrigin`, then the rational path owns the verdict),
`n69_a_transversal_first_ray_is_untouched` (identical ray AND identical
labels on three generic-position fixtures), and
`octree_candidates_yield_identical_labels` now runs under both settings and
asserts the ladder is byte-neutral there.
`crates/kernel-v2/tests/p0023_edge_contact_boolean.rs` asserts the honest
answer per op and that the containment net stayed SILENT — mutation-checked
2026-10-03: under `CHERCHI_GRAZE_AWARE_RAY=0` both tests fail with "the
P0023 containment net fired".

**Sharers.** 28 release `single_case` re-runs — the two edge-contact rows,
every M8 / Stage-0 coplanar customer (F0064, F0072, R0070, R0025, R0053,
R0081, C0044, C0056, C0065, C0067, R0015, R0100, F0086), the three C-series
non-manifold ERROR walls (C0046, C0107, C0108, each detail byte-identical)
and ten deterministically sampled CORRECT cases — **ZERO category moves and
ZERO detail moves**, with costs inside the recorded spread (F0072 747.3 s,
R0053 323.8 s, R0081 329.5 s, F0064 54.4 s). Full table:
`docs/yang_tail_triage.md`, "Sharers re-judged (N69)". The 18-cell C++
reference-parity oracle `parity_native_vs_sidecar` is green, as are the
cherchi-rs, yang-rs and kernel-v2 suites.

**What is still owed.** The corpus was not re-measured in the landing session
(a `full_corpus_categorized` run was already in flight), so the flip's
corpus proof is OWED — see the dated paragraph in
`docs/yang_functional_roadmap.md`.

**Remediation as originally scoped (now landed; kept verbatim).** Reject a candidate ray whose line
is coplanar with any candidate triangle of a DIFFERENT label that the ray's
own exact `in_ray_aabb` filter admits (both `orient3d(tri, v0)` and
`orient3d(tri, v1)` Zero — exact, no tolerance), and advance to the next
non-border origin, then to the Y and Z axes, before falling through to the
rational path. In the measured fixture this converts: A's other corners give
rays at `y = 0` that miss B's `y ∈ [0.01, 0.02]` cleanly. It is byte-neutral
on any input whose first ray already crosses transversally, which is every
corpus case that passes today.

It was not landed in the anchoring checkpoint because ray selection is the
single most load-bearing primitive in the stack — every boolean in the corpus
goes through it — and the change could not be corpus-validated in a session
barred from running the assay. **It landed later the same day** (the
remediation section above); the `full_corpus_categorized` run it asks for is
what remains owed.

**The P10 net that landed FIRST — and stays as the fallback.** Before the
remediation the wrong answer was LOUD, not silent; it remains armed behind
the correct labels, for any unsound inner label the §5 walk might still
produce on geometry nobody has measured yet:
`InsideOutError::InnerLabelOutsideInputBounds`
(`cherchi-rs/src/labeling/inside_out.rs`) refutes any inner label with a
containment PROOF — a patch labeled "inside input k" lies inside input k's
closed region, hence inside its bounding box, so an EXPLICIT patch vertex
strictly outside that box refutes the label outright. No tolerance, no band,
and it cannot false-positive on a true label, so every soundly-classified
input is byte-identical (verified: cherchi-rs, yang-rs and kernel-v2 suites
all green; F0064 (60.2 s), R0070 (47.9 s) and F0072 (724.9 s) hold SUPPORTED_CORRECT). It fires on both broken
orientations of the fixture, and it fired on one further input — the
`tpi_xcrossing` reference-parity fixture, whose inputs the suite's own
`EXCLUDED_FIXTURES` already documents as violating the labeling stage's
solid-input contract ("both backends emit junk that diverges"); that cell now
consumes `cherchi_rs::arrangement_mesh` (the ARRANGEMENT stage, well-defined
for an arbitrary soup) instead of labels it was ignoring, which makes the
exclusion mechanical rather than conventional.

**Pins.** `crates/kernel-v2/tests/p0023_edge_contact_boolean.rs` (all three
orientations × `Intersect`/`Union`, RED→GREEN, mutation-checked 2026-10-03:
with the net disabled both tests fail on the measured operand-copy volumes;
since the remediation they assert the HONEST answer per op plus "the net
stayed silent", and the mutation check is now `CHERCHI_GRAZE_AWARE_RAY=0`).
Corpus: P0023 (Intersect ⇒ `expected_solid_count: 0`) and P0024 (Union ⇒
`expect_rebuild_error: true`, the loud non-manifold refusal). Note the
document-level cases pin the HONEST answers only — Stage 1's vertex order
gives them a clean ray — so the silent wrong itself lives in the kernel-v2
pin, where the test owns the ordering.

### N68 — the §4.3.3 Case-IV rule-out fires only on a CLOSED phantom loop, so a phantom BUMP on a real curve rides through (found 2026-10-03, P0013)

**Paper:** §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:518-537`): "For both
methods, **if there is no solution in one of the two parametric domains, we
regard it as a solving failure and rule out the aforementioned Case IV**
where the meshes detect intersections that do not exist between the
surfaces." The clause is about ONE solution. §4.5.2 (`:659-670`) is the
remedy: "we increase the mesh resolution locally and re-optimize".

**Implementation gap (three layers, all measured on P0013 — full numbers in
`specs/yang_p0013_tip_land_under_the_chord.md` §2):**

1. `stage4_phantom::certify_phantom_loops` lifts the per-claim verdict to a
   CLOSED, CYCLIC component of refuted corners before it will STOP. P0013's
   minted Case-IV wedge (a star tip 9.2807e-6 inside the boss cylinder,
   pushed through it by a 14-gon whose sagitta is 5.4220e-4) has four
   corners, and its two z = 0 corners continue into the star outline's
   GENUINE intersection curve — so the component is open, no certificate is
   produced, and the phantom rides into Stage 6 and surfaces as kernel-v2's
   misnamed `ring rejected by CDT` on the output cap. A phantom BUMP on a
   real curve is structurally invisible to a loop-shaped certificate.
2. A claim whose shared B-Rep edge is CURVED is declined outright
   (`ClaimVerdict::CurvedEdge` — "no claim either way"), so the two corners
   that sit on the boss's bottom cap CIRCLE are never judged at all. Note
   that judging the circle's own parameter could not refute them either (a
   full circle has no out-of-domain parameter); the refutation available
   there is the PIERCED FACE's domain — the "second, independent
   refutation" `yang_433_case_iv_corner_phantom.md` §2 names and never
   built.
3. The §4.5.2 under-resolution demand the certificate would carry is
   dropped whenever its clearance floors at 0 (`if g <= 0.0 { continue }`),
   and the clearance was a 65-sample Lipschitz lower bound
   `min_d − len/(2·64)` whose slack SWAMPS exactly the configuration the
   certificate exists for. **Fixed for cylinders 2026-10-03**
   (`segment_cylinder_clearance`: `ρ` convex ⇒
   `min|ρ−r| = r − max(ρ(0), ρ(1))`, exact in two evaluations); cones keep
   the sampled bound.

**Architectural consequence:** the Case-IV population the kernel can rule
out is narrower than the paper's, by the shape of the phantom rather than by
any property of the solution. The a-priori alternative — the §4.3.3
derived-density guard (`edge_graze_min_rim_segments`) — now derives the
right number with layer 3 fixed (N = 152 on P0013, measured) but is gated
OFF behind `YANG_433_GUARD`: its 2026-08-27 broad-form flip was refused on
corpus evidence, and the narrowed corner-cluster form in the tree has never
been measured with a correct clearance behind it.

**Remediation (tracked):** `specs/yang_p0013_tip_land_under_the_chord.md`
§4 — P3 (re-measure and flip the density guard; the open step), with P2 (an
exact planar-face loop-simplicity postcondition on yang's output, so the
break is named where it is produced and the detect-then-refine wrapper can
gate on it) as the alternative route if the eager flip regresses again.

**State:** OPEN — remediation tracked (spec §4 P3/P2). Layer 3 is fixed for
cylinders; layers 1 and 2 stand.

**State (2026-10-17): OPEN** (compliance matrix L-1). The status index had
carried RESOLVED since 2026-10-03 (the LOCAL-form §4.3.3 density guard
always-on), while this body said OPEN. That guard was DELETED on 2026-10-14
with the §4.3.3 arm cluster (cleanup Phase 1: T3c detection and the §4.5.2
loop in its place); P0013 stays CORRECT through the loop (triage
§"2026-10-14"). Layers 1 and 2 stand: the Case-IV rule-out
(`stage4_phantom.rs:600` `certify_phantom_loops`) still acts only on a
CLOSED, cyclic, all-refuted component, and a claim on a curved edge is still
`ClaimVerdict::CurvedEdge`. The paper RULES OUT a phantom (`:529-531`); the
loop refines it away. The faithful rule-out depends on N80 (classification
after optimization).

**Amendment (2026-11-13): the cross-operand rim boost is deleted.**
`phantom_min_rim_segments` (`boolean_once`) rebuilt both operands at a rim
count derived from the gap of each disjoint cylinder pair, so that their
chord meshes could not overlap. It stood in for this rule-out a priori, on
cylinder pairs only, and against §4.1's "discretize each surface patch
independently" (`:397-402`). It had no ledger entry of its own (cleanup §2a,
matrix "code with no paper row"). Deleted under the owner's ruling of
2026-11-13 (roadmap §1 item 4). Without it the overlap reaches the
arrangement, the run fails, and the §4.5.2 loop refines the faces named:
F0088 adopts at density 2, C0117 at density 16. A pair whose gap the
loop's ceiling cannot clear stops loudly as `RefinementExhausted`. At the
ceiling of that date (16) the first such pair was a coaxial tube with a
1e-5 wall at r = 0.5; it adopts at density 64 since 2026-12-22 and is
pinned there
(`kernel-v2/tests/s434_typed_rim_seam_mint.rs::a_1e5_coaxial_wall_assembles_at_the_loops_sixth_doubling`;
it assembled under the boost). Corpus 360C / 0W / 9E / 5EE / 0T, no case
moved; eight outputs change and stay CORRECT (C0061, C0069, F0044,
F0087–F0090, R0021). Prospector seed 6 is verdict-identical with and without
it (188C / 0W / 10E / 2T). State unchanged: OPEN.

**Measured 2026-12-10 (F3 I2, `specs/yang_f3_i2_case_iv_filter.md`).** Under
the flip both customers (C0117 and the 1e-5 coaxial wall pin) fail the same
way: `IllegalIntersection` on the cap patches plus `OffSurfaceVertex`,
doubling with each refinement (36 / 72 / 144 / 288, then 0 for C0117 and 576
for the pin). Every phantom corner is a `CURVED-EDGE` claim (24 of 24 at
density 1), so layer 2 alone keeps the rule-out from ever running. The paper
filters Case IV by the optimizer and sends only Case V to refinement
(§4.2.1 `:443-448`); the reading — a curve with no converged point is Case IV
and is filtered — is put to the owner. State unchanged: OPEN.

**Owner ruling (2026-12-10): signed.** A mesh intersection curve on which
the §4.3 solve finds no point in both faces' domains is Case IV and is
filtered; a curve with a converged point is Case V and goes to §4.5. The
reassembly (spec §4 D3) is ours: the paper is silent there.

**D1 census built (2026-12-10, print-only).** `stage4_phantom::census_solve_components`
groups the A×B intersection edges by surface pair and counts, per connected
run, the vertices on both surfaces within d_p (spec §3.1). The unit is the
surface-pair run: the phantom pieces hang off real curves (layer 1), so a
whole-curve test never fires. Corpus unchanged (359C / 0W / 10E / 5EE / 0T);
of 185 cases reaching the site, C0117 alone has Case-IV runs (12 at density
1, all cylinder×cylinder, smallest miss 1.000e-4 = the wall's gap; none in
its adopted ×16 build). Rotation sweep verdicts identical; 911 builds reach
the site and only C0117's five (reference + 4 motions) have Case-IV runs.
State unchanged: OPEN.

**Measured 2026-12-22: C0117's runs are Case V; the filter has no measured
customer.** `stage4_phantom::census_case_iv_structure` (print-only,
`YANG_433_PHANTOM`) prints what a run with no vertex on both surfaces
separates. On C0117 at density 1 each of the 12 cylinder×cylinder runs goes
from the boss's bottom rim to its top rim, and each end is a rim vertex that
also ends a piece of the circle the bore cuts in the cap: a converged point
of the neighbouring pair. The bore's circle on each cap is six pieces with
six gaps, where the bore's 8-gon pokes outside the boss's 10-gon. The bore's
lateral is six patches inside the boss and ONE patch outside it (17,692
triangles): below the boss, above it, and the slivers between, joined
through the gaps. Removing the runs and merging across them (spec D2, D3)
would leave the bore's lateral one patch that no ray can label; the circle
that divides it is not in the mesh.

This is Fig. 8's last picture (`:471-473`: "the red and blue curves
represent adjacent surfaces. The two blue surfaces do not intersect, but
their meshes do"), Case V (`:440-442`), and each run is §4.5.2's C_p,
"bounded by two successfully optimized points p_f and p_b on boundary
curves belonging to different patches" (`:659-663`). The owner's reading of
2026-12-10 already says so: Case IV is a curve with "no converged point, so
§4.5.1 has no v0, v1 and §4.5.2 no p_f, p_b". The surface-pair grain of the
D1 census is finer than that reading and is a measurement, not the filter's
unit (spec §3.1, corrected). The paper's remedy for Case V is refinement
"repeated if optimization failure persists" (`:665-670`), and the loop
clears both customers once its ceiling lets it (N67 amendment of this
date): rotated C0117 at ×32, the 1e-5 wall at ×64.

What is left here: layers 1 and 2 as they stand, for a connected curve with
no converged point. No corpus case, sweep build or pin has one by the
solve's verdict, so the filter (spec §5, D2–D4) is designed and unbuilt.
State unchanged: OPEN.

### N2 — Stage-4 mesh-updating / CDT absent (relocation-only)

**Amendment (2026-11-29) — the construct pass read by action; its conic
reorder is DELETED.** `run_construct_passes` (`stage5_topology/construct.rs`)
is the second §4.4.1 site, run once after Stage 4. It had three actions on
an open seam of chartable owners. Counted per applied seam
(`YANG_REPAIR_CENSUS`) and switched off one at a time in one release binary
(temporary switch, deleted):

| action | corpus (374 cases) | rotation sweep (1,870 builds) | seed 6 (200 documents) |
|---|---|---|---|
| a line seam collapsed to its two end points | 3,234 seams | 13,054 | 9,238 |
| a conic seam given its §4.3.4 samples | 204 | 903 | 1,340 |
| a conic seam reordered to curve parameter | 0 | 0 | 0 |
| open conic chains reaching the pass out of curve order | 0 | 0 | 0 |

- **The reorder is deleted** (`SeamAction::ReorderConic`,
  `stage4_splice::reorder_cycles_to_curve` and its five tests). No chain
  reached the pass out of its curve's order in any of the 2,444 builds, on
  its own or ahead of a refinement: the order of a curve's points is
  §4.5.3's, made in Stage 4 (`sweep_reversed_intersections`, N29). A conic
  chain out of order is now left as it is and not refined; it stays for
  the emitted-loop checks, and `construct_conic_chain_out_of_order` counts
  it. Measured against the commit
  before: `results.json` byte-identical (360C / 0W / 9E / 5EE / 0T); all
  1,870 lines of the rotation sweep identical, hash included (1,386 OK /
  102 ERR / 8 DIFF); seed 6 189C / 9E / 2T, no document moving; yang-rs
  1,536 passed (1,541 less the helper's five tests); the new counter fires
  on no corpus build and no sweep line.
- **The line collapse has a customer and stays.** With it off: yang-rs
  tests, the corpus categories (ten details differ in their last digits)
  and seed 6 hold; the rotation sweep holds its totals, 1,386 OK / 102 ERR
  / 8 DIFF, with two lines changing places and 386 lines carrying another
  mesh hash. P0055 under motion 2 becomes OK. R0085 under motion 0 becomes
  an ERROR at its third operation: the second operation's result keeps
  three collinear vertices on a straight edge of a planar face, Stage 1 of
  the next boolean triangulates them into a zero-area triangle, and the
  arrangement refuses the operand (`NonManifoldInput`, two coincident
  triangles of one face). The collapse is what makes a straight
  intersection curve ONE edge between its junctions on the emitted body.
  The paper removes a curve's point only for being too close to another
  (§4.3.3, `:535-536`) and §4.3.4 only inserts (`:575-593`); its B-Rep
  edge is the curve itself, the boundary curves being "mapped back to the
  parametric surfaces by fitting the curve in the parametric domain"
  (§4.4.2, `:593-595`). So the collapse stands in for emission, and goes
  with F6, not with the update. Why P0055 under motion 2 fails with it on was not read.
- **The §4.3.4 refinement changes no status on the corpus or the sweep.**
  Off on its own, the corpus categories hold and one detail differs
  (R0081). Off together with the line collapse, the corpus results are the
  same file as with the collapse off alone, and the sweep has no further
  status move; 47 of its lines carry another hash (seed 6 not run in
  either mode). It is the paper's operation at the
  wrong site (N81: after the update, where the paper refines during
  optimization), on open `Circle`/`Ellipse` seams only (matrix 4.3-21..25).
  It stays until it is made in Stage 4 ahead of the update.

**Amendment (2026-11-24) — triangles a point merge leaves lapping over each
other are replaced inside the §4.4.1 update; `repair_fan_cluster` is
DELETED (N58).**

- **What a fold is.** Stage 4 merges curve points by rewriting indices
  (`collapse_vertex`: the same-point class merge N55 and the §4.5.3 sweep).
  A merge that carries a vertex across
  a neighbour it shares with the survivor leaves triangles lapping over
  each other: an edge more than two of one patch's triangles share. The
  patch's net directed boundary is still its boundary; only the
  triangulation inside it is no discretization of the surface any more.
  The paper merges the points of the curve and then triangulates
  (`:557-562`), so it never holds such triangles.
- **The update.** (1) `stage4_patch_chart::develop` charts a folded patch:
  an edge its triangles cover as often one way as the other is developed
  through all of them (it refused any edge with more than two triangles as
  `NotManifold`; it still refuses an edge covered two or more times oftener
  one way than the other, which is two sheets). The whole-patch CDT then
  replaces the lapping triangles like any others. (2) A fold on a patch
  the update does not rebuild whole stays as it is, and the loud gates
  stand (§4.4.3; the emitted-loop check). The part rebuild that replaced
  the lapping triangles alone where the whole patch was refused on the
  d(T) budget (`rebuild_patch_folds`, N106) is DELETED (2026-11-29): its
  folds were the beyond-corner collapse's (N112), and since that went it
  rebuilt nothing — corpus, rotation sweep (1,870 builds) and seed 6, with
  one refusal (R0050 under one motion, in a natural run the loop discards)
  that changed nothing. No folded patch reached the whole-patch CDT on
  those three nets either (`fold_whole_patch_rebuilt`, 0);
  `fold_left_on_unrebuilt_patch` counts a fold the update leaves.
- **Measured** (one release binary with the old pass switched off, the
  corpus unmoved and under four rigid motions, 1,870 builds): every sweep
  line identical to the baseline, hash included. The part rebuild ran four
  times: P0020 unmoved and under motion 3 (cylinder patch, 580 → 574 and
  578 → 572 triangles, the two builds the old pass repaired in an adopted
  run), and R0050 under motions 1 and 2, on a torus patch in natural runs
  the loop discards (rebuilt under motion 2, 517 → 515 triangles; refused
  under motion 1, `patch-boundary-mismatch` — that fold appears after the
  Fig. 11(b) merge, not after the trim, and is not read further). The
  whole-patch CDT replaced a folded patch 0 times in the 1,870 builds; a
  fold on a patch refused for another reason than the d(T) budget prints
  no census line, so that count is not known.
- **Limits.** The chain-fold fan arm and `local_fig11a_patch_plans` exist
  because of N106's refusal and retire with it (F5b). A fold that reaches
  a patch BOUNDARY (an edge shared three times, two one way and one the
  other) is not read by `patch_boundary_cycle`, so the update does not
  reach it in a build; no measured build holds one. The measurement above
  is the kernel of 2026-11-24, when the part rebuild still ran.

**Amendment (2026-11-22, later) — the Stage-5 corner merge is DELETED; the
§4.4.1 update reads a boundary chain the relocation put out of order as
Fig. 11(a).** `run_fold_merge_passes` (`stage5_topology/fold_merge.rs`), its
selector `stage4_fold_risk.rs` and the construct/merge alternation are gone
(about 1,150 lines); the construct pass runs once.

- **What the merge's sites are at entry to the update** (census,
  `YANG_441_UPDATE_CENSUS`, the six customers unmoved and under four
  motions). Each of the 26 crease sites arrives as a boundary cycle that
  already folds: two consecutive straight chain edges `q → p → b` on one
  line, `q` relocated in this pass and `p` not, `q` strictly inside
  `(p, b)`. On P0027 under motion 0, fourth operation: `q` is the junction
  of the crease of A:1 (cylinder) and A:2 (plane) with operand B; it lands
  0.0661 past the crease vertex `p`, on a chain edge 0.3327 long. The mesh
  arrangement had the junction on the other side of `p`.
- **The paper's operation.** Fig. 11(a), `:561-562`: "We locate the
  constrained edge containing q (the red edge) and split it using q". The
  constrained edge that contains the relocated `q` is `(p, b)`. The update's
  split map was seeded only from triangles that collapse under the
  relocation (matrix 4.4-12); a point carried past a chain vertex collapses
  none. `stage4_construct::seed_fig11a_chain_folds` seeds `(p, b) ↦ q` from
  the chain. The split's hairpin cancel (already there) then walks every
  holder `q → b`: a plane holder is rebuilt by the patch CDT, and a curved
  holder the d(T) budget refuses (N106) by the local fan re-CDT
  `rebuild_merge_fan`, written as one whole-patch plan so that the
  coupled-component check reads the complete result.
- **The rule's limits.** Straight chains only (three collinear points, at
  `tri_is_degenerate`'s identity); both edges are boundary-curve edges; `p`
  is unmoved and a vertex of one boundary curve (two boundary neighbours: a
  third makes it a model vertex, and a point relocated past a model vertex
  has left its curve, which the boundary-point certificate reads); `q` was
  relocated in this pass. A curved chain is not read.
- **A point relocated past two or more chain vertices (2026-12-01, spec
  `specs/yang_f2_fig11b_cdt_input_merge.md` §8.26).** The chain then walks
  `q → p₁ → p₂ → … → pⱼ → b` with `q` inside `(pⱼ, b)`. The fold is at
  `p₁`, and the vertex inside the long edge `(q, p₁)` is the unmoved `p₂`,
  which the rule above declined (`not-a-relocated-point`). The constrained
  edge that contains `q` is `(pⱼ, b)` and is split at `q`; the edge
  `(q, p₁)`, which the relocation stretched over `p₂ … pⱼ`, is split at
  them; the walk out and back is then edge for edge the same and the
  hairpin cancel leaves `q → b` in every holder. Each passed vertex is held
  to the rule of `p`: unmoved, on straight boundary-curve edges, a vertex
  of that one curve. Customer: F0072, whose union's natural run failed
  once an earlier result was tessellated otherwise (N81) — a junction of
  B's crease with a circle on A's coplanar face, moved from the circle's
  chord onto the circle and past two crease vertices, at 12 sites. The
  natural run is adopted again (10 Stage-4 runs for 14). Nothing else on
  the corpus, the rotation sweep or seed 6 changes: F0072's detail string,
  and the hash of four of its five sweep lines. **The second split is a
  reading, signed by the owner 2026-12-01** ("your fig 11a reading is
  approved", in reply to the reading put in prose with the cite):
  Fig. 11(a)'s sentence names the edge that contains
  `q`; splitting `(q, p₁)` at the chain vertices it now contains is the
  same operation on the edge the relocation moved. With three or more
  passed vertices the d(T)-refused holder's local fan arm is not taken
  (its plan removes one vertex an edge) and the patch stops loudly as
  before.
- **A patch of several input faces is updated one face at a time
  (2026-12-01, spec `specs/yang_f2_fig11b_cdt_input_merge.md` §8.27).**
  `merge_same_plane_patches` joins edge-adjacent faces on one plane (and
  coaxial cylinders, N111) into one patch; the update refused such a patch
  whole (`mixed-attribution`, 22 on the corpus in 13 cases). §4.4.1 updates
  the mesh of each surface, and "the generated trimmed meshes are still
  bijective to their corresponding surfaces" (`:559-560`): each face's part
  of the patch, as the flood fill finds it, is rebuilt on its own surface
  from its own boundary cycles (the Fig. 11(a) splits applied to them), the
  line between two parts a constrained edge of both, and the patch is taken
  when every part that holds an intersection edge, a split, or a moved
  degenerate triangle is rebuilt. Corpus: 20 of the 22 rebuild; the two
  others (C0044, C0048) are coaxial-cylinder merges whose parts the d(T)
  budget refuses (N106). Corpus 360C / 0W / 9E / 5EE / 0T, R0086's detail
  string the one difference; rotation sweep 1,385 OK / 103 ERR / 8 DIFF, no
  status moving, R0079 and R0086 lines differing in `hash`; seed 6 no
  document moving. The merge itself, which emits the parts as one face, is
  untouched (audit 4.4-21; N111).
- **A boundary that passes one chart point more than once: built, NOT
  wired (2026-12-03, spec `specs/yang_f2_fig11b_cdt_input_merge.md`
  §8.28).** The update's five `DuplicateVertex` refusals on the corpus
  (F0055 ×2, C0056, P0040 ×2) are one situation: a plane patch whose cycle
  passes one point twice — one mesh vertex (P0040), the two per-sheet
  copies of a pinch point (C0056, F0055's top face), or a line pinch run
  down on one copy of its vertices and back on the other (F0055's side
  face). The CDT's input is points and constrained edges of the parameter
  domain (`:556-561`), so the point is one point of it:
  `stage4_patch_chart::weld_passes` reads the passes as one polygon vertex
  and cuts a hole that touches the outer loop out of it, and
  `DomainChart::pass_corners` gives each triangle corner there the vertex
  of its own sector. `PASSES_WIRED = false`: production charts are
  unchanged and the five refusals stand, silent as before. Wired, P0040
  stays CORRECT (its polygon crosses itself; the refusal becomes a recorded
  T3 site) and two cases stop loudly on what the rebuilt patch uncovers —
  C0056 on a rim sampled at d_ε that the §4.3.4-refined tangent circle
  crosses (no whole-face §4.5.2 density uncrosses them; F3's locality
  does), F0055 on the path after any applied update, which cuts the circle
  0.083 beside a point where it touches an operand edge (the same stop
  with the weld off and the applied flag forced; a tangent contact the
  meshes do not find, spec §8.29). Both are answered before the wire-up,
  or taken as named dips by the owner's word. *(2026-12-09: the owner takes
  F0055's as a named dip when F1's flip lands — the flip re-reads the
  boundary after the keep and so forces it; `PASSES_WIRED` and C0056 stay
  held as ruled 2026-12-05.)*
- **A build whose update applies nothing is emitted from the Phase A read
  before the §4.3.4 refinement (found 2026-12-03, spec §8.29; N81).** The
  refinement splits mesh edges and does not set Stage 4's "topology
  changed" flag, so `stage5_topology.rs` recomputes the cycles and curves
  only when another pass sets it. F0055's natural run is such a build: 28
  curves for 33,796 intersection edges, its circle emitted as arcs
  between its Stage-1 vertices. With the flag set by the refinement (one
  binary, switch deleted) the corpus reads 359C / 10E — F0055 alone moves,
  to the render stop above — and no rotation-sweep line changes status
  (F0056 once and F0057 four times in `hash`). Not landed: it is a corpus
  dip, held by the owner 2026-12-05 and accepted 2026-12-09 as a named dip
  of F1's flip, which makes the same read (N80).
- **Measured** (one release binary, the corpus unmoved and under four rigid
  motions, 1,870 builds; counts are census lines, one per cycle and update
  call). 32 seeded (F0064 15, F0067 5, P0027 5, R0050 1, R0070 6). 48 found
  the split already in the map: 32 follow a seed of the same edge and point
  in the same call (the chain's other holder walks it the other way), and
  16 are splits a collapsed triangle had seeded (F0064 6, F0067 6, R0050 2,
  R0051 2). 9 fan arms, all applied (P0027 5, R0070 4). The Stage-5 merge,
  still wired in that binary, applied 0 times in the 1,870 builds. With it
  deleted the sweep differs from that binary's in no line.
- **What moved.** Against the tree before, 1,864 sweep lines are
  identical, geometry hash included. Six differ, with the same verdict,
  body count, Euler characteristics and distance to the unmoved body:
  P0027 under motions 0, 1 and 3, R0050 under 3, R0070 under 0 and 3. In
  five of the six the render-mesh volume moves too, in its fourth to
  seventh digit (the largest: P0027 under motion 3, 1.576035 for
  1.575688; the unmoved body reads 1.575593 and the other motions
  1.575533 to 1.575814). Those five are builds in which a natural run the
  update had refused, and the §4.5.2 loop had then refined to density 2,
  now carries no such site: five natural runs are adopted as built (P0027
  under motion 0, one, and under motion 3, two; R0050 under 3, one; R0070
  under 0, one) and R0070 under motion 3 keeps one `MissedIntersection`
  of four sites. Read on P0027: each site removed is `§4.4.1 update
  refused patch …: its cycles cross`, on a cylinder or a plane holder of
  the chain; under all four motions every emitted body has the same face
  loops with the same areas as printed (four digits), and under motions 0
  and 3 loops on the cylinders and planes carry other sample counts (the
  last body: one cylinder loop and one plane loop, five samples fewer
  each). The exact volume of P0027 is not available to the sweep.
- **In runs the loop still discards**, the same sites go: F0064 unmoved 20
  for 18 (below), under motion 0 10 for 8 and under motion 1 13 for 10;
  F0067 unmoved 5 for 4 (its `RelocationDiverged` site); and R0050 under
  motion 3, whose union now starts from the unrefined body, records
  `RelocationDiverged` where it recorded `NonManifoldMesh`. The conic
  folds T3c reads in discarded natural runs are as before (R0070 160,
  F0064 10, R0095 6).
- **Verified:** the rewrite tier green; corpus 360C / 0W / 9E / 5EE / 0T;
  prospector seed 6 189C / 0W / 9E / 2T, every verdict and signature as
  before; the always-on harness, 105 binaries, none failing.
- **One error message moved: F0064 reports 18 unresolved sites for 20, and
  stays an ERROR.** In its natural run the update refused five plane
  patches on z = 0.7339 — 618 and 620 because their cycles crossed (two
  `IllegalIntersection` sites), 622, 626 and 628 on a boundary mismatch.
  The chain reading seeds three splits in that call and all five are
  rebuilt. Two of the three inside points, v1208 and v1213, are the
  vertices the run's four `ReversalUnresolved` sites name as removal
  targets. The other trigger counts are unchanged (BoundaryDomainFire 2,
  CurveLeftDomain 4, six conic folds, MissedIntersection 2,
  ReversalUnresolved 4), and each refined run reports the same failures.
- **Not read here: a chain fold whose inside point this pass did not
  relocate.** 16 census lines in five builds (F0072 under motions 0, 1 and
  3, 8; C0043 under motion 3, 6; R0051 unmoved, 2). F0072's are the builds
  in which T3c reads its 12 straight folds, in runs the loop discards;
  whether they are the same vertices was not read.
- **Read, not measured:** the coupled-component check compares the
  component's old triangles with the NEW triangles of its plans, so a plan
  that replaces part of a patch (the d(T) arm's per-triangle plans,
  `local_fig11a_patch_plans`) cannot pass it unless every triangle of the
  patch changed. No census separates that arm's component outcomes.

**Amendment (2026-11-22) — the fold the corner merge hid is read on the
emitted body; §4.5.2 refinement does not remove it; the merge's on-curve
arm is deleted.** The trigger the amendment below asks for is landed as T3c's
adjacent-edge reading (`boolean::failures::output_loop_spurs`, N83).

- **The body was read.** P0027 under motion 0 with the merge switched off
  (a temporary switch, not landed): the fourth operation's result carries a
  fold on a STRAIGHT crease of operand A, in both crease faces (A:1 and A:2).
  Each loop walks 0.0661 out to the overrun vertex and back along an edge
  0.3327 long; the sine of the angle between the two edges is 7.0e-15. The
  third operation's natural run carries the same shape (0.0723 on 0.3292) and
  the §4.5.2 loop discards that run for another site.
- **The reading's own quantity, censused** (print-only, one release binary):
  the corpus unmoved and under four rigid motions a case, 1,870 builds, 4,396
  emitted bodies. Of about 660,000 loop corners where two straight edges
  leave the vertex within 1e-3 (sine) of each other, 46 are at or below
  4e-12 and every other one is at or above 1e-2. The 46: 34 cracks (C0056,
  one in each of its five builds; F0055, 29 over its four motions — exact
  tangential contacts, N83), and 12 folds in F0072 under motions 0, 1 and 3,
  which the merge does not remove. No conic corner folds. With the merge off
  the reading finds a STRAIGHT fold in eleven builds of five of its six
  customers (F0064 unmoved and under motions 0–2, F0067 unmoved, P0027 under
  motions 0, 1 and 3, R0050 under motion 3, R0070 under motions 0 and 3), and
  a CONIC fold in eleven natural runs of three (R0070, R0095, F0064): the
  on-curve arm's sites, below.
- **A second adopted fold, which the sweep did not show.** With the merge
  off, P0027 under motion 1 adopts its third operation's only run with a fold
  in it, and the final body is still bit-identical to production's: a later
  operation removes the shape. So "bit-identical without the merge" was true
  of the final bodies and not of every intermediate one.
- **Read as a trigger** (same binary, a temporary switch). With the merge on,
  the seven cases above (the six customers and F0072) are line for line the
  production sweep, geometry hash included: F0072's folds are in runs the
  loop already discards. With the merge off, every build is again line for
  line production except P0027 under motions 0 and 1, which stop loudly as
  `RefinementExhausted` with two fold sites. Refinement does not remove an
  overrun crease vertex: a finer crease has more vertices for the junction to
  pass. That agrees with the paper, which answers this configuration inside
  the §4.4.1 update (Fig. 11(b), `:562-564`) and not by §4.5.2.
- **Consequence.** A removal of the merge is now loud where it is wrong, and
  the merge retires when the update applies Fig. 11(b) to the boundary cycle
  before it triangulates (or with N106's refusal, F5b). The input backtrack
  rule (`BRep::normalized_without_backtrack_spikes`, task #146) merges the
  same straight shape quietly on an operand; with the reading in force no
  Boolean adopts a body carrying one, so its remaining customers are bodies
  no Boolean made. Not measured.
- **The merge's sites were two populations, and one is retired.**
  (`YANG_441_VERBOSE` over the six customers unmoved and under four motions,
  30 builds, 113 merges applied.) In 26 the two faces holding the victim are
  on ONE operand, across a crease (P0027 5, F0067 2, R0050 2, F0064 11,
  R0070 6): a crease vertex that a relocated junction passed, the selector's
  unmoved-apex arm. The builds holding one are exactly the eleven with a
  straight fold when the merge is off. In 87 one holder is on each operand
  (R0070 80, F0064 4, R0095 3): a vertex of the intersection curve itself
  that was relocated past the end of its run, the on-curve arm (§I13c,
  `oncurve_terminal_overrun`, always on since 2026-08-25 for R0003). That
  arm is DELETED (about 70 lines of selector and 150 of its tests; one test
  pins that a moved apex on a curve is censused and not merged).
  - *What its sites are.* Without the arm the reading finds 176 conic folds
    in the six customers' 30 builds, all in eleven NATURAL runs (R0070 in
    all five builds, 34 / 28 / 32 / 32 / 34; R0095 unmoved and under motions
    0 and 3, 2 each; F0064 unmoved 6, under motions 0 and 1, 2 each). No
    refined run and no adopted body carries one. In ten of the eleven runs
    the fold count equals the run's `ReversalUnresolved` count; the eleventh
    is F0064 unmoved (6 folds, 4 reversal records), where the coordinates
    were read: the two fold vertices are v1293 and v1297, the two vertices
    the reversal step left in place because removing them moves 1.393e-2 and
    1.503e-2, over its 2·d_ε gate of 1.086e-2 (`stage4_correct/reversal.rs`,
    a logged tolerance, not the paper's). So the arm merged, after Stage 4,
    a curve vertex whose removal the §4.5.3 step had refused and recorded,
    in a run the §4.5.2 loop discards for that record among others. The identity of fold
    and reversal vertex is read on F0064 unmoved only; on R0070 and R0095 it
    is the count.
  - *What moves without it.* No body: the 1,870 sweep lines are identical,
    geometry hash included; the corpus is 360C / 0W / 9E / 5EE / 0T; seed 6
    is verdict for verdict the same (189C / 0W / 9E / 2T). The natural runs
    above now record their folds beside their reversals, and one message
    shows it: F0064 unmoved stops with 20 unresolved sites where it stopped
    with 14 (`IllegalIntersection` 8 for 2), the one changed line of
    `results.json`.
  - R0003, the arm's anchor, has no merge of either kind today (census of
    2026-11-21). The construct/merge alternation built round the arm stays,
    unread.
- **Unread:** why F0072's folds survive the merge, and which later
  operation removes P0027 motion 1's fold (the input backtrack rule is the
  candidate).

**Amendment (2026-11-21, roadmap F2 "retire the repairs it subsumes") — the
Stage-5 Fig-11 corner merge was measured for retirement and STAYS.** The pass
(`stage5_topology/fold_merge.rs` `run_fold_merge_passes`, selector
`stage4_fold_risk::fold_merge_sites_censused`, fan rebuild
`stage4_construct::rebuild_merge_fan`) merges a boundary vertex a relocation
overran, after Stage 4. The paper merges or removes such a vertex inside the
§4.4.1 update (`:562-564`), so the pass is a second site of the same operation
(matrix 4.4-13, N81). Its run and group absorption and corner re-homing arms
were deleted the same day (N113).

- **Where it applies** (`YANG_REPAIR_CENSUS` at `7caa1a89`): 4 corpus cases
  unmoved (F0064, F0067, R0070, R0095); 17 of the 1,870 builds of the corpus
  under four rigid motions a case, in 6 cases (those four, P0027, R0050);
  4 of 200 prospector seed-6 candidates.
- **Switched off** (one release binary, a temporary switch, not landed):
  the unmoved corpus customers and the seed-6 customers emit bit-identical
  bodies. Under rotation, 372 of the 374 cases were run (F0085 and R0081 were
  not finished; the pass applies in neither) and every build is bit-identical
  except **P0027 motion 0**: three bodies with χ = 2 and the same mesh volume
  (1.575676), no error, and a shape 8.06e-3 of the diagonal away from the
  unmoved body (3.5e-4 with the merge), from the fourth operation on.
- **What that body is** (one trace: `YANG_441_VERBOSE`, `YANG_452_PROBE`,
  `YANG_441_UPDATE_CENSUS`). The numbers fit a zero-area spur: a face loop
  that walks 0.066 along a crease of operand A, from the relocated junction
  to the crease vertex it overran and back (8.06e-3 of the 8.196 diagonal is
  the distance between the two; the emitted loop itself was not read). χ and
  the volume do not see a spur, and `output_loop_crossings` counts two
  segments that straddle each other's lines, which an edge walked out and
  back does not.
- **Where it comes from.** The Boolean concerned runs once, with an empty
  failure set. Its §4.4.1 update refuses the cylinder patch holding the
  crease vertex on the d(T) budget (N106), which records nothing; by the
  census it rebuilds the plane patch on the other side of the crease, so
  with the vertex still on its cycle. The corner merge then removes the
  vertex by a fan rebuild in both patches. The build's other corner merge is in a run the
  §4.5.2 loop discards: there the update refuses both holders as
  `cdt-crossing`, which is a recorded T3 site, and the refined run is
  adopted with no merge.
- **The update's refusals on the corpus** (same census, every run of every
  case, 16,368 patch updates): 14,675 rebuilt; 1,281 refused on the d(T)
  budget in 170 cases (N106, unrecorded); 349 refused as crossing cycles in
  37 cases (recorded, T3; 180 of them in C0117); 25 boundary mismatches,
  22 mixed attributions, 8 other CDT refusals, 7 plans keeping a moved
  degenerate triangle, 1 chart refusal.
- **Consequence.** The merge stays, pinned by
  `test-harness/tests/rigid_motion_sweep.rs::p0027_moved_rigidly_is_the_unmoved_body`
  (motion 0 reads `DIFF` without the merge). Its one measured customer is a
  d(T)-refusal site, so it retires when the update no longer leaves an
  overrun boundary vertex behind a refused patch: with N106's refusal (F5b),
  or by the update applying Fig. 11(b) to the boundary cycle before it
  triangulates. Either way a trigger has to read a spur on the emitted
  body first, so that the removal is loud where it is wrong.
- **Unread:** why only one motion in four reaches that refusal, and whether
  the corner merges of the other customers (F0064, F0067, R0070, R0095, R0050)
  sit at d(T) refusals or at crossing refusals of discarded runs.

**Amendment (2026-10-17, compliance matrix L-5 / M-5 / F-2).** Three
corrections to the update below. (1) It claimed "redundant / near-boundary
interior removal"; the rebuild removes a curved interior point only when it
is exactly collinear with a boundary segment (`stage4_construct.rs:568`,
1e-9 relative), and spec 2b §3's chart-distance-below-d_ε removal is not
built. (2) The Fig. 11(c) empty-loop insert (`:559-560`, `:564-567`) is
MISSING: its one implementation was deleted in Phase 0 as "subsumed by d(T)
seeding", but that seeding fires only on curved `ChordDegradation`; loop
interiors are covered only because the Stage-2 arrangement already
triangulates them. (3) A refused patch was SILENT — `update_patches`
`continue`d on every refusal and maps an `apply_rebuild_batch` error to 0 —
where spec 2b §3 says a refusal records a §4.5.2 failure site (matrix F-2).
**Fixed 2026-10-17** for the one class that is a failure: a CDT
`TriangulationFailed` (the patch's cycles cross in its chart, §4.5.4)
records a T3 site naming the faces at every vertex of the patch's
intersection edges (the surfaces C_p traverses — the patch's own face alone
did not converge, R0011 / R0074). The other refusals are this entry's open
capability gaps (unsupported chart, d(T) budget, degenerate or coincident
input). Corpus 349C / 0W / 19E / 5EE / 1T — R0044 CORRECT in 1194 s alone,
past the 900 s budget: the M-1 cost (triage §"2026-10-17 (F-2, F-3)"). WHERE the update runs (on the kept submesh, after
classification) is N80; that it runs in three places is N81.

**Update (2026-10-16) — the per-patch re-CDT is LIVE (cleanup Phase 2b
increment 1, spec `specs/yang_441_phase2b_patch_update.md`).** After the §4.3
dedups and before every Stage-4 repair, each patch an intersection edge bounds
is re-triangulated in its surface's chart against its own cycles
(`stage4_construct::update_patches` → `rebuild_patch_planar`: CDT with the
cycles as constraints, exactly-collinear interior removal (see the
2026-10-17 amendment), the d(T)
budget — §4.4.1 `:546-571` steps 2, 3 and 5; step 1, r_A = r_B = r, is the
relocation already live). Postcondition: the rebuilt patch's DIRECTED
boundary equals the replaced triangles' (the paper's "maps boundary curves
to boundary curves"; watertightness inherited, §4.4.3) — without it F0064
and F0067 went CORRECT → ERROR (a rebuilt patch exposed an edge its
neighbour did not pair). Corpus 358C / 0W / 11E / 5EE / 0T, zero moves,
14,983 patches rebuilt (wall 1079.3 s vs 1111.2 s). STILL OPEN: refused
patches keep relocate-in-place — θ-wrapping cylinder bands (105 cases),
the d(T) budget rule (31), chart crossings / degenerate input (36 + 38),
torus / sphere charts (22) (spec §6) — and the eight repair passes are not
yet retired (Phase 2b increment 2, one per corpus run).

**Update (2026-09-13) — the FIRST class closed, and it closed at Stage 1, not
Stage 4.** Spec `specs/yang_433_tangent_point_mesh_update.md`. C0058/F0058 are
cyl×cyl POINT tangencies where the two TESSELLATIONS never meet at the tangent
point (at Stage-4 entry no mesh vertex within 1e-9 of it), so no Stage-4
relocation could create the crossing the output needs — relocation moves
geometry, not connectivity, and the band between the section curves has ZERO
width there, so refinement is not a route either (yang2023 §5.4). The fix is the
literal §4.4.1 sentence *"Then we set r_A = r_B = r"* applied to ONE point: mint
the exact tangent point (§4.3.3's collinear-normal test, closed form in
`boolean::tangency`) into BOTH operands' Stage-1 meshes with identical bits,
through the face-interior override channel P3a #146 / P3b inc-2 already use. The
two inscribed surfaces then fall away from the shared apex with different
second-order forms and the exact arrangement produces the four alternating
A,B,A,B sectors itself — no downstream special case. Corpus 287C → **289C**,
zero detail moves. This does NOT close N2: the general pre-boolean trim + CDT is
untouched, and the line-tangency (F0060), torus (R0050/C0065) and
plane-tangent-cylinder (R0038) arms are unchanged. It does establish that for a
tangency the pipeline's own missing information is a POINT, and Stage 1 is where
it can still be supplied.


**State:** OPEN — remediation actively tracked; investigation on this component follows the in-entry status.

**Update (2026-10-14, cleanup Phase 0 — `specs/yang_faithful_cleanup.md`).**
The #169 banked mesh-update primitives that never ran in production —
`replan_degenerate_cylinder_patches`, `remesh_nonmanifold_patches`,
`run_meshup_splice_passes` and the `stage4_splice` loop, all of
`stage4_update` but `Patch`, the I2c input-edge refinement, and the N2-3a
fold-risk PLANNER (`FoldRisk`, `rank_fold_risks`, `classify_folds`, …; the
selector layer the live Fig-11 merge reads stays) — are DELETED with their
gates (`YANG_MESHUP_ENABLE`, `YANG_MESHUP_RECDT`, `YANG_N2_RECDT_ENABLE`,
`YANG_441_BOUNDARY_EXIT` / `_INPUT_REFINE` / `_CORNER_MERGE` / `_RIM_TRIM`,
`YANG_S4_FIG11_MERGE`, `YANG_S4_FOLD_RISK`). Git history is the bank. The
N55 finding stands: that machinery greened nothing because it was aimed at
the wrong population. **Phase 2 of the cleanup builds §4.4.1 from the paper
(`:605-660`, Fig. 11): merge-with-retriangulation replaces `collapse_vertex`
+ `repair_fan_cluster` (N58), the §4.5.3 sweep takes the paper's ORDER
instead of N29's victim ranking, and every §4.3 collapse carries
carried-surface containment.** N2 stays OPEN until that lands; the
remediation vehicle is now the cleanup spec, not epic #169.
**Remit expansion (2026-07-17, user-ratified N6 closure):** N2 also carries
the **§4.5.4 removal** half transferred from N6 — remove/refine the
illegal mesh self-intersections the shipped detection finds. Concrete
worklist: the `YANG_SELFX_PROBE` fire-list (53 cases, 33 CORRECT, of
relocation-minted seam chord-crossings — spec
`specs/yang_173_selfx_detector.md` §6/§7), a ready-made target set for the
#169 mesh-update loop.

**Code location (refreshed 2026-07-12 — the god-module was decomposed; `lib.rs`
is now 161 lines):** the production Stage-4 path is
`crates/yang-rs/src/stage4_correct.rs::stage4_relocate_and_correct` (`:723`) plus
the relocation helpers in `crates/yang-rs/src/stage4_relocate.rs`. It relocates
existing intersection vertices only — there is still NO CDT/mesh-update call in
the production path (see "Increment status" below for the built-but-unwired
primitives and the partial closed-form remediation).

**Paper section:** §4.4.1 — mesh updating via CDT + split/merge/insert +
per-triangle `d(T)` recalculation.

**Current behavior:** `yang-rs` trusts the sidecar-trimmed mesh and performs only
intersection-vertex relocation onto the exact curve + the §4.5.3 reversed-point
sweep. No remeshing/CDT runs, yet the `lib.rs:6-14` stage docstring lists
"Stage 4 (§4.4.1): Mesh updating via CDT" as if present. Distinct from legacy
**D1** (which concerns `crates/kernel/`).

**Severity:** fidelity gap, **not** a current correctness hole for analytic
inputs — the sidecar mesh is validly trimmed and `check_watertight_2manifold`
gates the output.

**Remediation:** roadmap milestone for real Stage-4 remesh; in the interim, add a
doc note (or a loud `YangError`) so the stage list is not mistaken for a running
CDT. **Status (2026-07-12): PARTIALLY REMEDIATED, still OPEN.** The general CDT
mesh-update remains unwired, but a series of exact CLOSED-FORM junction handlers
has shipped that resolves the specific over-determined-junction sub-family that
was the dominant Stage-4 ERROR class (enumerated under "Partial remediation"
below). No user sign-off — the core §4.4.1 CDT deviation is not closed.

**Increment N2-1 landed (2026-07-01):** the faithful §4.4.1 mesh-updating
*primitive* now exists, unit-tested in isolation, but is **not yet wired** into
`stage4_relocate_and_correct` (so the deviation is not yet closed). Two pieces:
- `cherchi_rs::cdt_with_interior_constraints` — CDT of a planar patch that
  inserts an intersection polyline as interior constraint edges (Fig 11 `split`:
  each segment becomes a shared edge on both sides). Deterministic, no interior
  Steiner points, rejects crossing constraints (no silent Steiner split, P9/P10).
- `yang_rs::stage4_update::stage4_mesh_update` — the parametric-domain primitive
  implementing Fig 11 `split` (splice on-boundary points into the loop) / `merge`
  (fuse a patch vertex within `merge_tol` of a curve point, moving it onto the
  curve) / `insert` (a closed loop enclosing no patch vertex gets one interior
  centroid point), then calls the CDT. Invariants I1–I6 (constraint realized, no
  flips, boundary→boundary, area conservation, merge/insert monotonicity,
  determinism) are unit-tested.
Spec: `specs/n2_stage4_mesh_updating.md`.

**Increment N2-2 landed (2026-07-02):** the §4.1.2/Fig-6 per-triangle `d(T)`
recompute the §4.4.1 mesh update calls for ("we recalculate d(T) to maintain
controllable error") — `yang_rs::stage4_dt::{eval_uv, d_of_t}`. The paper's
control-net bound is implemented exactly, generalized from NURBS to our
analytic surfaces: every curved `Surface` is a surface of revolution with an
EXACT rational-Bézier patch representation (Piegl & Tiller ch. 8), so the
covering rectangle of the triangle's uv corners is subdivided to ≤90° spans
(positive weights) and `d(T) = max` control-point-to-triangle distance —
certified by the convex-hull property + convexity of point-to-triangle
distance. `eval_uv` pins the parametric embedding (ortho_basis frames; sphere
uses the canonical ẑ axis) that N2-3's patch extraction must share. Unit suite
(19 tests, I1–I7) + adversary suite (`tests/n2_dt_adversary.rs`, 23 probes)
incl. a mutation-kill matrix (arc-scale flip / subdivision skip / weight drop
all caught). Spec: `specs/n2_stage4_dt_recompute.md`.

**Increment N2-3a landed (2026-07-02) + N2-3 wiring grounding:** instrumenting
all four Stage-4 repair STOPs showed ZERO live hits (yang-rs suites, campaign,
194-case assay) — the "Stage 4 hits loud stops" premise is stale, so the
`stage4_mesh_update`/`d_of_t` wiring is deferred until a consumer exists. The
grounding trail instead found and fixed the live §4.5.5/§4.4.1-faithfulness
defect: Stage-0 minted overlay rim-chord subdivision vertices at CHORD
positions (off the exact circle by the sagitta — R0072's `VertexOffSurface`
class, silent in release). N2-3a mints them on the exact rim `Curve::Circle`
(radial projection / exact circle∩line for crossings) behind a fold-validity
gate; the gate's revert population (coarse rims where exact placement inverts
overlay triangles) is the first recorded LIVE consumer for overlay-level mesh
updating — the natural first wiring site for the N2-1/N2-2 primitives. Spec
(with the full grounding trail in §0): `specs/n2_stage4_junction_cluster_merge.md`.

**Remaining for sign-off:** wire the N2-1/N2-2 primitives into the first
measured consumer (the Stage-0 fold-gate revert population is the recorded
candidate; Stage-4 wiring only when a Stage-4 consumer appears), retiring the
residual chord-position mints behind watertight / reference-parity oracles.

**A live STAGE-4 consumer population now EXISTS (2026-07-08 diagnosis).** The
`Stage-4 relocation region … LocalRefinementRequired` STOP is the single dominant
assay ERROR mechanism — **12 of 41 ERROR cases** in the current baseline
(`target/assay_kv2_report.json`): R0004, R0015, R0017, R0019, R0032, R0044,
R0047, R0049, R0070, R0077, R0096, F0059. Per-site census (env-probe on the
`Stage4RegionInvalid` sites in `stage4_relocate_and_correct`) decomposes them:

- **Over-determined conic JUNCTION audits** (sites ~9801/9817/9832/9849/9867 —
  "a vertex shared by BOTH a circle and an ellipse edge … loud STOP"): the
  largest sub-family. F0059 (ellipse × circle), R0004/R0017/R0019 (cone-conic ×
  conic). These are **NOT genuine ambiguities** — the vertex's exact position is
  the transversal common point of the DISTINCT surfaces incident at it (proven:
  F0059 v5 → {plane y=−0.25, cyl A, cyl B}; R0019 v25 → {plane, cone₁, cone₂}).
  The torus block (~10560) already solves the identical problem for degree-4
  torus junctions via `relocate_onto_implicit_triple`; the conic side just lacks
  the equivalent handler. Design spec: `specs/yang_stage4_conic_triple_junction.md`.
- **Line+circle junction, line ∥ circle-plane** (site 10435): R0015 — degenerate
  (no transversal junction); genuinely hard.
- **torus∩torus** (site 10546, `tori.len() != 1`): R0096 — out of v1 scope.
  *UPDATE 2026-07-17 (#172): scope lifted — a second torus now joins the
  implicit-pair partner set (base = first torus at the vertex), so
  torus×torus lateral edges and torus×torus×plane junctions relocate via the
  existing pair/triple Newton. R0096 ERROR→CORRECT (baseline 250C/0W/57E).
  R0044's N52 torus×torus attribution was REFUTED by the same probe — its
  v11 is a cylinder×cone `SurfacePair` endpoint that is also a conic
  endpoint (surface-pair endpoint-mix STOP) → P3-junction class.*
- **Projection / solve failure** in a per-curve relocation helper: R0077.

**KEY FINDING (prototyped + reverted 2026-07-08):** a general conic
triple-surface junction handler (mirror the torus block: aggregate the ≤3
distinct incident surfaces from `inc0`, `relocate_onto_implicit_triple`, derived
1/sinθ displacement gate) is CORRECT and safe — it cleanly relocates the F0059
and R0019 junction vertices onto all three surfaces, holds **0 WRONG** and loses
no CORRECT across 78/294 assay cases, and only fires on mixed-curve junctions
(all currently ERROR ⇒ structurally zero-regression). **BUT it converts ZERO
cases on its own:** resolving the junction advances every target to a *deeper*
wall — F0059 → Stage-6 `NonManifoldOutput` (a T-junction, exactly the N2 CDT
gap), R0019 → a second junction, others unchanged. Moving a relocated vertex
without the Fig-11 CDT re-triangulation of its incident patch just relocates the
failure downstream. The prototype was therefore reverted (per P4/DoD: a
behavior-changing branch with no green reproduction test and 0 conversions is
not landable standalone).

**Conclusion — the junction handler and the N2 CDT mesh-update must land
TOGETHER.** The concrete next increment: (1) reinstate the general conic
triple-junction relocation (spec above), (2) wire `stage4_update::stage4_mesh_update`
(the built, unit-tested Fig-11 primitive) to locally re-CDT each moved vertex's
incident patch in the parametric domain so Stage 6 sees T-junction-free topology,
(3) recompute `d(T)` via `stage4_dt::d_of_t` for the new boundary triangles.
F0059 (cyl×cyl 90° union, ~0.4s, single clean junction family) is the canonical
red→green target. Oracle: assay 0 WRONG + F0059/R0019 ERROR→CORRECT.

**PARTIAL REMEDIATION — shipped closed-form junction handlers (2026-07-12
refresh).** The "junction handler + CDT must land together" conclusion above held
for the GENERAL mesh update, but the specific over-determined-junction sub-family
(a vertex lying on ≥3 exact surfaces, formerly the largest LRR sub-class) turned
out to be resolvable WITHOUT a local re-CDT, by relocating the vertex exactly onto
all its incident surfaces in closed form. These handlers shipped between tasks
#131–#146 and each converted its target cases to CORRECT with 0 WRONG. They
constitute the "partially remediated" status; the general §4.4.1 CDT remains
absent (see below):

- **Rim-junction insertion (Stage-1)** — `boolean.rs::rim_junctions_against`
  (`:1039`), dispatcher `rim_junction_overrides` (`:1632`), wired at
  `boolean.rs:1832`/`1855`, BRep constructors `brep.rs:322`/`:376`. Inserts exact
  lobe-corner junction vertices into the Stage-1 mesh before tessellation
  (spec `yang_rim_junction_insertion`).
- **circle∩line closed form** — `boolean.rs::circle_line_roots` (`:1171`,
  consumed `:1217`/`:1282`). The exact rim-plane quadratic for the junction point.
- **Triple relocation** — `stage4_relocate.rs::relocate_onto_implicit_triple`
  (`:251`): the torus-block Newton generalized to relocate a ≥3-surface vertex
  onto all constraints simultaneously (the reinstated general handler the 2026-07-08
  note prototyped; spec `yang_stage4_conic_triple_junction`).
- **circle × parallel-plane-line junction** — `stage4_relocate.rs::pp_line`
  (`:930`) + `pp_line_circle_junction` (`:981`), dedup `dedup_single_pp_line`
  (`stage4_correct.rs:3676`), map `vert_pp_circle_junction` (`stage4_correct.rs:1669`).
  See N30 (task #146).
- **cone-hyperbola junction (KV16)** — `stage4_relocate.rs::ConeHyperbolaReloc`
  (`:1076`), map `vert_cone_hyperbola` (`stage4_correct.rs:769`); geometry
  `geom.rs::{hyperbola_point,hyperbola_param}` (`:206`/`:259`).
- **cone-ellipse same-type junction (KV16/KV16b)** —
  `stage4_relocate.rs::ConeEllipseReloc` (`:1026`), `cone_ellipse_residual`
  (`:1210`), map `vert_cone_ellipse` (`stage4_correct.rs:761`), `same_type_junction`
  routing (`stage4_correct.rs:778`/`1739`). See N31 (task #127).

These share the exactness certificate `junction_certificate_band`
(`stage4_relocate.rs:70`/`:95`, `TAU_WORK.max(8·ε·L)`) and the scale-aware Newton
work floor `1e-13.max(8·ε·L)` (`stage4_relocate.rs:268`) — both documented as
tolerance decisions in N31.

**STILL OPEN — the general §4.4.1 CDT mesh-update remains UNWIRED.** The
faithful Fig-11 primitives built under N2-1/N2-2 —
`stage4_update::stage4_mesh_update` (`stage4_update.rs:89`) and
`stage4_dt::{eval_uv (:69), d_of_t (:101)}` — have NO production call sites at
HEAD; every caller is a `#[test]` (`stage4_update.rs` tests L469+, `stage4_dt.rs`
tests L649+, `tests/n2_dt_adversary.rs`). *(Update 2026-08-15: `d_of_t` gained
its FIRST production consumer — the §4.4.1-epic I2d chord-degradation gate in
`stage4_construct::rebuild_patch_planar`, which certifies pre- vs post-rebuild
max d(T) on curved-patch re-CDTs and refuses coarsening rebuilds loudly; spec
`yang_441_trim_cdt_construction.md` §4-I2d. `stage4_mesh_update` itself remains
test-only.)* Stage-4 remains relocation-only: when
relocation + §4.5.3 correction cannot converge, the pipeline loudly STOPs with
`YangError::Stage4RegionInvalid { reason: LocalRefinementRequired }`
(`errors.rs:69`/`:123`) rather than doing the local CDT the paper prescribes —
~45 return sites across `stage4_correct.rs` plus `stage4_relocate.rs`
(`:826`/`:872`/`:1159`/`:1166`). The residual LRR cases (e.g. the true-degenerate
R0015 line∥circle-plane, torus∩torus R0096, and the mixed-curve junctions whose
relocation succeeds but whose incident patch then needs a T-junction-free
re-triangulation) are the remaining N2 work. Paper basis: §4.4.1 "Mesh updating"
(`refs/text/yang2025_hybrid_boolean.txt:605+`) + §4.5.2 "Local refinement"
(`:659+`).

**Update (2026-07-29) — the ring-fold trio is measured; N2 owns a 16-fold subset
of ONE of the three cases.** The three cases routed here on 2026-07-29 (R0074,
R0011, F0045 — see `docs/yang_tail_triage.md` §"SCOPED") were re-probed before any
machinery was built, with the fold probe upgraded to record operand-qualified
incidence, the actual `intersection_curves` candidate set, the displacement
vector, and each fold's turn angle at the **pre-Stage-4** positions. Results:

- **R0074: 16 folds MINTED by Stage 4** (turn_pre 0.00° → 179.9x°) and **62
  INHERITED** from the Stage-2/3 boundary cycle (already >120° before Stage 4,
  perturbed by a median 1.25°). The straddle statistic that routed all 78 here is
  a correlation the direct pre/post turn measurement does not support. N2 owns the
  16; the 62 route upstream (#146 near-dup). **R0074 will not green from
  mesh-updating alone.**
- The minted subset's mechanism is precise: relocation displacement exceeds the
  **pre-relocation spacing** of adjacent chain vertices — median **3.85×**, max
  **81×** (pre-spacing 9.101e-6 vs displacement 7.404e-4, the known near-duplicate
  pair). The displacement is ~97% NORMAL to the chain, so what inverts local order
  is its magnitude relative to the spacing, not its direction. `ratio < 1` is
  violated by 14/16 minted and respected by 56/62 inherited — a working acceptance
  criterion. Yang Fig-11 `merge` (fuse a vertex within `merge_tol` of a curve point
  rather than moving both independently) is the paper's prescribed handling, and
  the primitive is the already-built, unit-tested, still-unwired
  `stage4_update::stage4_mesh_update`.
- **F0045 is not this class** — its 4 fold apexes are own-rim Fig-11 q triple
  points (`A:Cylinder+A:Plane+B:Cylinder`). The inc-3 handler for q
  (`stage4_boundary_curve.rs::plan_triple_point_reseats`) skips them because its
  closed form requires the third surface to be a `Plane`; the capability step is a
  rim-circle ∩ cylinder seat via the existing `relocate_onto_implicit_triple`
  Newton under the existing `satisfies_all_surfaces` certificate.
- **Blocking gap:** F0045 and R0011 both take a §4.5.3 collapse (89→88, 853→847
  verts), which renumbers vertices and makes the positional oracle unavailable —
  their minting and displacement are UNMEASURED. Composing the
  `compact_unreferenced_verts` remap into `S4_MOVED` is the enabling increment.

**Update (2026-08-19d) — the ring-fold class is CLOSED for its Fig-11 half, and
the 2026-07-29 F0045 reading above is RETRACTED.** That note called F0045 "not
this class" on the strength of its fold apexes' incidence (`A:Cylinder+A:Plane+
B:Cylinder`), while recording in the same breath that F0045's minting and
displacement were UNMEASURED (the §4.5.3 collapse renumbering was the blocking
gap, since closed by `probe_remap_pre_pos`). Measured now, F0045 IS this class,
and is its cleanest witness: its fold apex is a PLAIN rim grid vertex that never
moved, and the relocated junction beside it stepped 2.382e-2 across a 1.283e-2
spacing — straight over it. Turn at the apex 27.69° (exactly the rim's own
360/13 grid step) → 167.34°, apex residual 0 on both its surfaces.

The family census (`YANG_S6_LOOP_SIMPLICITY` over all nine `ring rejected by CDT`
cases) reports `cross_inherited = 0`: every measurable non-simple output loop is
`class=MINTED_BY_S4`. The Fig-11(b)→(c) merge landed gated
(`YANG_441_FOLD_MERGE`, spec `yang_441_trim_cdt_construction.md` §4-I6) with a
threshold-free selector (`stage4_fold_risk::fold_merge_sites`) and a LOCAL fan
re-triangulation (`stage4_construct::rebuild_merge_fan`) — **not** the whole-patch
`rebuild_patch_planar`, which declines every merge in this family on
`ThetaUnwrap` (encircling laterals) or `TriangulationFailed` (patches still
carrying other folds). F0045 and R0090 convert; corpus 263C → **265C/0W/43E/1EE/0T**
with zero other deltas.

N2 stays OPEN, and the census separates the remainder into TWO classes this
increment deliberately does not touch (`apex_minted = 0` family-wide, so every
rejected inversion has an apex that genuinely moved; the split is on whether
BOTH the apex's incident cycle edges are intersection-curve edges):

* **ON-CURVE** (R0044 163/188 + 96/109, R0053 62/83 + 12/12, R0095 13/20) —
  two vertices of the SAME chain crossed each other = §4.3.4 chain ORDER (the
  `ReorderConic` action, deleted 2026-11-29), on `Hyperbola`/`SurfacePair` curves I5-1b already
  records as staying per-segment. Merging there would discard an analytic
  certificate.
* **OFF-CURVE** (R0011, R0025, R0074, R0085 — 100 % of their inversions) — a
  RELOCATED vertex crossed a neighbour on a PLAIN boundary. **Anchored
  2026-08-19e (spec §4-I7): the relocation is CORRECT** — the torus arm's
  `tangent_plane_corridor(d_eps, sinθ)` gate is satisfied with room to spare —
  but `d_eps` is 27–1000× the local segment, so a move well inside the
  off-curve budget spans many local edges. It splits by displacement over the
  corner's own shorter edge into **LOCAL** (R0011 median 1.48×, most of R0074;
  the converted F0045 sits at 1.86×) — absorbable by the I6 merge once it has a
  both-moved survivor rule (surface-incidence richness, KV15b I1b) — and
  **GROSS** (R0085 median 6.07×, 42 % beyond 10×) which is §4.5.2 local
  refinement's trigger. N2 carries both halves.

**Update (2026-08-06) — the SPLICE LOOP is built; the §4.4.1 layer stack is now
complete end-to-end, still unwired.** `crates/yang-rs/src/stage4_splice.rs`
joins the three banked layers (`SurfaceChart` → `patch_from_cycles` → the
two-sided conformal driver) to the forward mesh. It orders each side's seam
vertices into a chain, merges the two chains into ONE shared curve carrying
every vertex either side contributes, unwraps the cylinder `θ = ±π` seam
(declared this loop's job by both lower layers), runs the driver, and maps the
result back into MESH index space so each shared-curve point becomes **one**
mesh vertex used by both sides. `apply_splice` performs the write-back, keeping
`TriangleAttributionMap` in lockstep with `mesh.tris`.

- **The shared-vertex identity in step 5 is the correction to the 2026-08-05
  negative result.** That trial substituted a bare `collapse_vertex`, which
  rewrites triangle indices without rebuilding the patch, so the surrounding fan
  was left inconsistent and Stage 6's 2-manifold gate fired. Here the patch is
  genuinely re-triangulated in the parametric domain, per Fig-11, whose merge
  happens INSIDE that re-triangulation (`:555`, caption a–c).
- **The C0044-class repair is demonstrated end-to-end** (`stage4_splice.rs`
  tests): two planar patches whose shared edge is subdivided on one side only
  start with three imbalanced directed edges; after the splice the whole-edge is
  gone and both halves pair anti-parallel. The coarse side reaches the extra
  vertex through the Fig-11(a) boundary-edge SPLIT arm — the paper's own
  mechanism, not a special case.
- **Orientation is decided by MEASUREMENT, not by a basis convention:** a
  chart's in-plane basis has arbitrary handedness relative to the surface
  normal, so each side's replacement triangles are compared against the original
  patch's area vector and flipped only if they oppose it.
- **Stated limitation rather than a silent one:** `patch_from_cycles` projects
  BOUNDARY cycles only, so a spliced patch is re-triangulated from its boundary
  plus the curve. For a planar patch the dropped interior vertices are
  geometrically redundant; for a CURVED patch they carry chord fidelity, so the
  splice refuses with `CurvedPatchInteriorVertices` instead of coarsening the
  surface. Carrying them through needs them threaded into the primitive's
  `interior` list and interacts with the N2-2 `d(T)` recompute the paper asks
  for in the same paragraph — a later increment, not a band.
- **The selector is deliberately NOT baked in.** This module is the mechanism;
  which patch pairs to hand it (`detect_nonmanifold_seams` post-hoc, or the
  `stage4_fold_risk` plan pre-emptively) stays a separate, separately-measured
  decision. **Next: N2-3b step 2** — wire it behind `YANG_MESHUP_ENABLE` as a
  single post-pass in `stage4_relocate_and_correct`, gate-OFF byte-identical.

**Update (2026-08-06b) — the splice loop is WIRED (N2-3b step 2), and the
selector measures ZERO customers. Re-reading §4.4.1 in full names why.**
`stage5_topology::run_meshup_splice_passes`, gated `YANG_MESHUP_ENABLE`, at the
end of Stage 4 (after the §4.5.3 collapse and Fig-11 recomputes, so `infos`,
`intersection_curves` and `mesh` describe the same mesh). One splice per pass —
`apply_splice` renumbers triangles, so every other patch's `tri_indices` goes
stale the moment one lands — then the same compact + `compute_phase_a`
recompute the collapse path does. `d_eps` = `stage4_chord_band` (the
primitive's own documented meaning); `merge_tol` = `TAU_MODEL`, declined loudly
rather than shrunk if the chord band is tighter.

- **Gate-OFF is byte-identical by construction** (the whole block sits inside
  the env check); yang-rs suite green, and F0067/R0011 produce identical
  verdict strings gate-ON and gate-OFF.
- **MEASURED NEGATIVE, all four intended cases.** F0067, R0011, R0074, R0085 all
  report `no non-manifold seam regions` — the block runs (no `SKIPPED` guard
  trips) and finds nothing to do. Their wall is `TessellationFailed "ring
  rejected by CDT"`, a Stage-5/6 face-RING defect, NOT a half-edge imbalance in
  the Stage-4 mesh. **`detect_nonmanifold_seams`'s own doc claims it is
  "consumed by the splice loop"; that claim was inherited, not measured, and on
  this evidence it does not cover this class.**
- **THE PAPER SENTENCE I HAD NOT READ** (`refs/text/yang2025_hybrid_boolean.txt`
  :552-570, right column — the §4.4.1 body, which the two-column extraction
  separates from its own heading at `:605`): *"The intersection curves on the
  parametric surfaces are mapped to the meshes M_A and M_B … **Then we set
  r_A = r_B = r**, so that the two polylines in the meshes coincide with the
  intersection curve on the Bézier surfaces. Next, through CDT we obtain valid
  discretizations of the trimmed meshes."* The exact analytic curve is the
  **AUTHORITY** and TRIMS both meshes; flip-freeness is justified *"since the
  intersection curves are regular"* — by the curve's own monotone sampling.
- **What that makes wrong in the current splice.** It derives the seam polyline
  from the MESH's relocated vertex chain (`merge_seam_chains`) and keeps the
  patch's existing cycles as the CDT boundary. When Stage 4 has moved a vertex
  past its neighbour (F0067: 3.7e-3 relocation against a 6.4e-4 segment) that
  chain is ALREADY self-crossing, so re-triangulating from it preserves the
  crossing. The Fig-11 merge arm cannot rescue it either: it is bounded by
  `merge_tol`, and a 3.7e-3 overrun is four orders above `TAU_MODEL`.
- **NEXT INCREMENT, and it is a change of AUTHORITY, not a tolerance:** source
  the seam polyline from `intersection_curves` (the exact per-edge `Curve` map
  already in scope at the wiring site), sampled monotonically along the curve,
  and let it REPLACE the seam portion of each patch's boundary rather than be
  constrained into it. That is what "we set r_A = r_B = r" prescribes.

**Update (2026-08-06c) — the CURVE-AUTHORITY fix is built; it is correct, and it
still does not reach the four cases. The crossing is not an ordering inversion.**
`stage4_splice::order_along_curve` + `reorder_cycles_to_curve` (the latter deleted 2026-11-29) implement §4.4.1's
"we set r_A = r_B = r": where the seam's exact curve is a closed-form conic, ITS
parameter order governs the seam and both patches' boundary cycles adopt it,
rather than the mesh chain's adjacency (which is the PRE-Stage-4 chord polygon's
order). Reuses `stage4_correct::conic_param` — the same parameter §4.5.3 already
reads "points progressing along the intersection curve in sequence" through, so
there is only ONE notion of "along the curve" in the crate. An open seam's
endpoints are junctions shared with other patches, so a reorder that would move
one is a loud `SeamEndpointsReordered`. 10 unit tests, including the F0067 shape
(mesh chain 0°→60°→30°→90° repaired to 0°→30°→60°→90°) and an arc across the
parameter's own branch cut.

- **Still zero conversions, and the reason is now TWO-layered.**
  1. *Measured:* the `detect_nonmanifold_seams` selector reports no regions on
     F0067/R0011/R0074/R0085, so the curve authority is never reached at all.
  2. *Not repairable by reordering even if it were reached:* the
     `YANG_S6_LOOP_SIMPLICITY` scan on F0067 shows crossings at loop-index pairs
     **5–7 apart** ((24,31), (42,49), (26,33), …) — a vertex crossing a DISTANT
     part of the outline, not an inversion between seam neighbours. And
     `stage5_loop_simplicity`'s own anchor says why: the relocated vertices' loop
     neighbours are *"the other operand's own profile corners, not relocation
     candidates"*, which do not lie on the intersection curve at all. Ordering by
     curve parameter can only fix inversions AMONG vertices on that curve.
- **The MECHANISM F0067 needs is §4.5.1's step truncation — but its TRIGGER does
  not fire, and that gap must be named rather than glossed.** §4.5.1 "Optimize
  across boundaries" (`:672`) describes exactly F0067's failure: *"Instead of
  taking a full step length that takes the point to a position p1 outside the
  surface S2 where the point is initially located, we truncate the step so that
  the point moves to p on the boundary curve C_b between S2 and the neighboring
  surface S1 … After obtaining the correct position of p, we first solve the
  intersection points q1 and q2 on C_b."* A point clamped to its own patch's
  boundary curve instead of overshooting past it is precisely what stops a
  relocated vertex leaving its side of the outline.
  **However**, §4.5.1's stated trigger is an *erroneous region* — points that
  "cannot converge to a distance of 0 within their domains", bounded by two
  converged points v0/v1. F0067's relocations CONVERGE exactly (the 08-04
  finding that retired the §4.5.2 label). So this is a mechanism borrowed
  ACROSS triggers, not a section this case falls under. Recording it as
  "F0067 is §4.5.1" would repeat the §4.5.2 error precisely — conflating a
  mechanism with the condition the paper invokes it under.
- **Two sections now describe machinery this class needs while neither's trigger
  claims it.** That pattern itself is the finding: the paper has no stated
  handler for "relocation converges, and the converged position is outside the
  patch the vertex belongs to". Either the d_ε constraint is meant to preclude
  it (§4.4.1: "the d_ε constraints cannot be guaranteed either. Therefore … we
  trim and update the meshes"), or it is a genuine gap in the paper for our
  Stage-0-minted chord-vertex inputs.
- **NEXT, and it is a MEASUREMENT, not a build:** census how many Stage-4
  relocations land outside their own patch's boundary loop — the population a
  §4.5.1-style truncation would clamp — and check it against the loop-simplicity
  `cross>0` set (9/47 ERROR, 0/261 CORRECT). If those two populations coincide,
  the mechanism is identified by agreement of two independent signals, which is
  this campaign's own standard of evidence. Read-only probe first.
- **The §4.4.1 machinery is not wasted**: it is the correct repair for a seam
  whose two sides disagree, proven end to end on the C0044 fixture. It is simply
  not what these four cases need.

**Update (2026-08-06d) — THE CENSUS. Every self-crossing loop in the corpus is
MINTED by Stage 4; `cross_inherited = 0` everywhere. The repair belongs on the
RELOCATION side, and the §4.4.1 mesh update is confirmed to be the wrong place.**
`YANG_S6_LOOP_SIMPLICITY` now re-scans each loop at the PRE-Stage-4 positions
(`S4_PRE_POS`, so it needs `YANG_S5_FOLD_PROBE` too) and classifies each
non-simple loop `MINTED_BY_S4` vs `INHERITED`, with `n_moved` and the existing
`disp_over_min_seg`. Full 312-case sweep (`single_case` per case — the
`ASSAY_JOBS` driver nulls child stderr):

| signal | ERROR | SUPPORTED_CORRECT |
|---|---:|---:|
| `nonsimple > 0` (incl. touch/spike) | 8 / 47 | **1** / 261 (F0055) |
| **`cross_minted_by_s4 > 0`** | **8 / 47** | **0 / 261** |
| `cross_inherited > 0` | **0** | **0** |

- **`cross_minted_by_s4` splits the corpus PERFECTLY**, and strictly better than
  raw non-simplicity: F0055 is the one SUPPORTED_CORRECT non-simple loop and it
  is TOUCH-only (`cross=0`), exactly as the 08-03 census recorded. Two
  independent framings agree, and the disagreement (F0055) is explained rather
  than waved off.
- **The 8:** F0045, F0067, R0004, R0011, R0049, R0074, R0085, R0100.
- **`cross_inherited = 0` across all 312 cases** is the decisive column. Not one
  self-crossing loop predates Stage 4. **⇒ there is nothing for a §4.4.1
  mesh-update to repair here** — it re-triangulates a defect that Stage 4 has
  already created, which is precisely why both gated trials (08-05
  `collapse_vertex`, 08-06 splice) moved zero cases.
- **Mechanism, quantified:** across 133 minted loop-instances,
  `disp_over_min_seg >= 1` in **131 (98.5%)**, and `>= 20x` in 87. The
  relocation displacement exceeds the local segment it belongs to, so the vertex
  cannot stay on its own side of the outline. The single exception is R0100
  face=4 at **0.77x** — a minted crossing whose displacement is BELOW the min
  segment, so ratio-over-1 is very nearly sufficient but not strictly necessary;
  that one loop needs its own look before any gate keys on the ratio.
- **`n_moved` is NOT 1 in general** (1..83 across the 8; F0067 alone spans 1..7).
  An earlier read of "one moved vertex per crossing loop" came from the tail of
  one case's output and does not survive the full sweep — the crossing is not
  always a single overshooting vertex.
- **8 vs the 9 recorded on 08-03:** not investigated. Per the 38-vs-16 lesson, a
  historical count measured on a pipeline ~40 commits ago is not a reproduction
  target; the meaningful invariant here is `inherited = 0`, which is structural.
- **NEXT: §4.5.1's step truncation, on the relocation side.** "Truncate the step
  so that the point moves to p on the boundary curve C_b … then solve the
  intersection points q1 and q2 on C_b" is the paper mechanism matching this
  census. Its stated trigger (non-convergence) still does not fire here, so it is
  a mechanism borrowed across triggers and must be scoped by measurement: gate
  it, apply it to the 8, and require the 261 to stay byte-identical.

**Update (2026-08-06e) — the §4.5.1 STEP TRUNCATION is built, and measurement
scopes it OUT: the crossing is a JOINT effect of several relocations, not one
overshooting point.** `crates/yang-rs/src/stage4_truncate.rs::max_simple_step`
answers, exactly, how far a loop vertex can travel along its relocation step
before its own loop crosses. Candidate steps are found EXACTLY — with the vertex
travelling affinely, every orientation determinant of a segment pair is affine in
`t`, so each pair contributes ≤3 exact rational roots and no transition can be
missed — and the intervals between them are classified by `scan_cycle`, the same
exact classifier the census uses, through a now-shared `projection_axes` so the
two cannot drift onto different planes. 7 unit tests.

- **The predicate is CROSSINGS, not simplicity, and landing ON the boundary is
  the point.** At the truncation the loop generally TOUCHES — which is precisely
  what §4.5.1 asks for ("the point moves to p ON the boundary curve C_b"), with
  the touch then resolved by solving `q1`/`q2`. A truncation stopping strictly
  short of contact would be a band. The first version of this module used
  `is_simple()` and its own test caught the error.
- **MEASURED — the paper's per-point truncation does NOT explain this class.**
  With every moved vertex tested SOLO against the otherwise-pre loop
  (`YANG_S451_ALL_MOVED`), **14 of 15** minted crossing loops across F0045,
  R0004, R0011, R0049, R0100 are **ALLSOLOSAFE**: no single vertex's own step
  causes the crossing. Only one loop has a single-vertex culprit. §4.5.1
  truncates ONE point's step; here the defect is collective.
- **JOINT truncation works, but at a price that likely just moves the wall.**
  Scaling every moved vertex by one common factor (`YANG_S451_JOINT`, uniform
  1/200 grid — not bisection, since crossings are not known to be monotone in
  `t`) yields a positive crossing-free `t` for all 23 measured loops, but the
  distribution is punishing: 0.995 down to **0.025**, with 7 of 23 at ≤0.075.
  A joint truncation at 0.075 undoes ~92% of the relocation, leaving the
  vertices near their Stage-0 CHORD positions — i.e. it would trade a CDT
  crossing for exactly the `d_eps` / VertexOffSurface error Stage 4 exists to
  remove. That is a defect swap, not a repair (P9/P10).
- **⇒ Truncation is not the repair for this class either.** The relocation
  targets are individually correct (each vertex converges onto the exact curve)
  yet collectively inconsistent with the loop's shape. That points at the
  SAMPLING of the curve rather than at clamping steps — but that is an
  inference, not a measurement, and the next increment should test it before
  anything is built on it.
- **NOT measured:** F0067, R0074 and R0085 are too slow for the solo sweep
  (O(roots x m^2) per moved vertex); the joint sweep covers R0074 but not F0067
  or R0085. The 14/15 claim is bounded to the five cases named above.

**Update (2026-07-15) — R0038 REMOVED from the N2/CDT class; it is near-tangency
(#137).** The exploratory `replan_degenerate_cylinder_patches`
(`stage4_correct.rs`, gated `YANG_N2_RECDT_ENABLE`, off in production) targeted
R0038 as the sole degenerate-*cylinder* case. Edge-incidence ground truth
(`YANG_RECDT_INC`) refutes the "degenerate CDT" framing: R0038 is a **plane
tangent to the cylinder along one generator** (all six seam verts at θ=0.34725),
and its zero-area triangles are **load-bearing conformal seam triangles** —
5 of the 7 cylinder-side seam edges are presented *only* by a zero-area cap, and
the seam pinches (verts 18,19 degree-3+). No keep-interior re-CDT can be both
non-degenerate AND reproduce the plane's overlapping-collinear seam, so re-CDT
provably cannot green it (unpaired edge (14,21) fwd=1/rev=0). This increment
**deleted the fragile z-reconstruction** that manufactured a wrong fine chain;
the re-CDT now uses the verbatim cross-attribution seam and **self-validates**
via the existing degree-2 boundary gate → a clean `LocalRefinementRequired`
LOUD STOP on the pinch instead of a downstream non-manifold surprise. Gate-ON
full assay unchanged (241C/0W/49E, byte-identical). R0038 belongs to the
§4.3.3 near-tangency epic (task #137), not N2. Full analysis:
`specs/yang_n2_stage4_cdt_mesh_updating.md` §5c.10.

**Amendment (2026-10-22) — a cone patch carrying its APEX as an interior
vertex is refused, not flattened.** `rebuild_patch_planar_bounded`'s I13a
guard ("a patch touching or crossing the apex station refuses loudly")
read only the patch's BOUNDARY vertices. A cone patch whose apex is an
interior mesh vertex carried it into the CDT at chart `(θ, 0)` — a point
with no azimuth — so the rebuild dropped the apex fan and wrote a secant
polygon. On the yr23 hyperbola fixture (a cone sector capped by a plane)
the cone patch went flat onto its cap, `remove_doubled_membranes` deleted
24 of the 28 coincident triangles, and the "union" shipped as a 4-triangle
sliver of volume 1.0e-17 (input shell 4.19e-3) that still passed χ = 2 —
a silent wrong at HEAD, masked by an oracle that read topology only. The
guard now applies to interior carries at or behind the apex station
(`ConstructError::ApexInPatch`; the patch keeps its triangles, as every
refusal does). Pin: `yr23_cone_hyperbola.rs` oracle 2 asserts the union
keeps the shell's volume (red-verified: 1.0e-17 vs 4.19e-3 without the
guard). Corpus 353C / 0W / 16E / 5EE / 0T, the baseline rows exactly — no
corpus case carries a cone apex inside an intersected patch. yang-rs
1505 / 0.

**Amendment (2026-10-30, corrected 2026-10-31) — Fig. 11(a) boundary-edge
splitting inside `update_patches_ex`; the post-hoc `(3d)` triangle-unzip
pass RETIRED, its local repair arms kept ONLY for the N106 refusal class
(Roadmap F2 Step 2; matrix `4.4-12` DEVIATES → PARTIAL).** Fig. 11(a) (`refs/text/yang2025_hybrid_boolean.txt:561-562`,
*"We locate the constrained edge containing q (the red edge) and split it
using q"*) now runs inside the §4.4.1 update: `collect_fig11a_edge_splits`
collects split chains, every patch whose cycle carries a split edge (or a
relocated degenerate triangle) is subdivided and re-triangulated by the
patch CDT (`rebuild_patch_planar_bounded_ex`), and each coupled component of
patches sharing a split edge is committed atomically or not at all. The
post-hoc `(3d)` unzip block in `stage4_correct.rs` and its helpers
(`MutualPair`, `resolve_simple_degenerate_split`,
`resolve_synchronized_degenerate_split`, `resolve_mutual_degenerate_pair`,
are deleted. **What is still not the paper:** (1) the
TRIGGER is a relocated triangle that has already collapsed
(`tri_is_degenerate`, `DEGENERACY_IDENTITY_REL`), taking its longest edge —
the unzip's trigger — not "the constrained edge containing q": a q relocated
onto a curved boundary off the chord collapses nothing and is not split, and
a collapsed triangle's long edge may be interior to a patch; (2) splits along
one edge are refused only on EXACTLY equal parameters (the 2026-10-30 text's
"Δt ≤ 1e-9" band does not exist in the code); (3) a patch with a relocated
degenerate triangle but no intersection edge is now rebuilt whole by the
patch CDT (near-curve interior removal and the d(T) budget included) where
the unzip touched two triangles — output drift, corpus-neutral. **2026-10-31
correction:** Step 2 as first committed fell back to `local_fig11a_patch_plans`
whenever the patch CDT refused — the unzip's simple / mutual / synchronized
arms moved inside the update, not the paper's mechanism (independent review
2026-10-30). Census (`YANG_441_UPDATE_CENSUS`, full corpus): 166 split seeds
in 24 cases; 7 patches (2 cases) resolved by CDT, 24 patches (11 cases) by
the arms. The arms' refusal reasons (10-case census): 11 `ChordDegradation`
(the I2d budget, N106), 6 plan-keeps-moved-degenerate (F0067), 5 planar CDT
`DegenerateInput` / `DuplicateVertex`, 2 `ChordCertify`. Two were defects of
the update, fixed here: a patch whose HOLE cycle came first was charted with
the hole as outer and the CDT carved the region away (`DegenerateInput`;
`patch_from_cycles_shifted` now takes the largest-|area| loop as outer —
pin `the_enclosing_loop_is_the_outer_whatever_its_cycle_order`; yr10's
relocated cap, 3 of 20 minority-wound slivers before, is now one sign), and
a split that lands on a vertex already on the same cycle makes the cycle
touch itself (P0040, `DuplicateVertex`; open — the trimmed region is two
lobes and the patch CDT takes one simple outer loop). **The arms are
kept only behind the N106 refusal:** `local_fig11a_patch_plans` runs only for
a patch the update refused with `ChordDegradation` (the d(T) budget, N106);
every other declined component leaves its moved degenerate triangle for
`validate_relocated_triangles`, a loud `DegenerateTriangle` STOP that becomes
a §4.5.2 failure site (F0067, P0040, R0051 reach it and end CORRECT). With
the arms off entirely, R0059 and P0005 — both `ChordDegradation` patches —
go CORRECT → ERROR (`DegenerateTriangle`, the loop does not clear it);
an earlier arms-off run that held 360C still carried the N106 refinement
trial, which rebuilt exactly those patches. The arms retire with N106. Pins: `update_patches_fig11a_declines_zero_area_pair_tied_and_same_apex_loudly`
(a zero-area single-triangle patch has no CDT: declined atomically, mesh
untouched, loud STOP), `update_patches_fig11a_splits_r0063_planar_crease_opposite_winding_pair`,
and the migrated `s442_side_labels` pins. `N2` stays **OPEN**: the trigger
(above), the remaining refusal classes (`4.4-03`, `4.4-07..09`, `4.4-16`, the
self-touching split cycle, N106), Fig. 11(b)'s threshold (`4.4-13`), Fig.
11(c)'s insert (`4.4-14`) and near-curve removal (`4.4-15`).

---

## PERMANENT and DELEGATED deviations (deliberate divergences; one signed, forty-five awaiting re-adjudication)

Deliberate divergences with recorded rationale. Sub-groups: signed (N7 only, on the A15.1 basis); batch A (in-scope substitutions); batch B (reference-bug corrections, design decisions, P5 shipped fixes); batch C (scope). **Since 2026-10-14 every batch A/B/C entry is DELEGATED, not PERMANENT** (the directive at the top of this file; governance A15.7): the 2026-07-17 "no opinion" answer was a delegation, and a delegation is not approval. The section keeps its position and its entries' text so that citations by line stay valid.

### N7 — Stage 3 uses closed-form algebraic SSI instead of §4.3 Newton/geometric optimization

**State:** PERMANENT — signed off (in-entry sign-off, 2026-06-02; mirrors the N1 rationale the user approved 2026-05-28).

**Code location:** `crates/yang-rs/src/stage3_ssi.rs` (`surface_to_quadric` `:56`,
`ssi_curve_to_curve` `:218`, intersection-edge selection via `curve_contains_point` `:296`);
prompt `specs/yang_pr_yr9_stage3_ssi.md`.

**Paper section:** §4.3 (521-593) — Newton (§4.3.1) / geometric (§4.3.2) /
method-selection (§4.3.3) / curvature refinement (§4.3.4).

**Current behavior:** `ssi_rs::intersect` returns the **exact** closed-form
Circle/Ellipse/Line; the relevant arc is selected by endpoint containment. This
is a deliberate, **superior** substitute for the analytic-primitive scope —
closed-form is exact and more robust than Newton iteration on NURBS Bézier
sub-patches — a natural consequence of the **D14**/analytic-only scope. (§4.3.4
curvature-based polyline refinement and the tangent/small-loop distinction are
not implemented; moot for Circle/Ellipse/Line, open for general analytic pairs.)
Documented in the PR-YR9 spec; recorded here for ledger completeness.

**Severity:** low (documented design substitution, not a hidden divergence).
**Sign-off:** *signed off* — sound in-scope substitution, mirroring the N1
rationale.

**Amendment (2026-12-31, roadmap F4 — an intersection edge is typed after
its points converge; `specs/yang_f4_type_after_convergence.md`).** The entry's
"the relevant arc is selected by endpoint containment" is no longer how the
curve is chosen. `stage3_ssi::type_after_convergence` runs §4.3's
optimization on each of the edge's points first (`converge_onto_pair`: the
geometric method of §4.3.2, and App. C's Newton where the tangent planes
are parallel), and the edge's curve is the one closed-form candidate that
holds every converged point within `d_p` (`:535-537`). No mesh position is
tested against a band, no edge direction against a tangent, and no rule
names a curve kind. No solution, or converged points that name no one
curve (one on each of two branches, or both where two branches cross), is
the paper's solving failure (`:528-532`) and goes to the §4.5.2 loop as the
`AmbiguousCurve` T1 failure it was. Measured before it was built, print-only
beside the band reading on all 23,182,163 intersection edges of the corpus:
23,181,919 named the same curve (29,185 of them along a line of tangency,
by the Newton), 218 are named where the band reading stopped, 16 have a
point on each of two branches (`F0059`), 4 have no solution (`P0026`), 6
stop both ways, and none is named differently (spec §4). What stays this
entry's signed substitution is that a closed form NAMES the curve at all:
the paper's intersection is the polyline of converged points. Three
readings are UNSIGNED (spec §6): `d_p` is taken at the point's magnitude;
the closed form is read after convergence; a curve is an edge's when it
holds both converged endpoints. The Stage-4 line relocation reads its line
the same way (`stage4_correct.rs`, the `Curve::LineSegment` arm): with
Stage 3 converted and that site still choosing by a band on the mesh
positions, two parallel cylinders touching along a line stopped there under
three rigid motions the corpus does not hold (`C0043` motions 1 and 2,
`C0056` motion 3 — a chord point beside the line of tangency is 5.5e-2
from it). Stage 4 re-derives the line from the same points with the same
function; it does not yet carry Stage 3's answer. What Stage 4 still reads
from bands is how far a relocation may TRAVEL (the line loop's budget, N46;
the cylinder×cylinder ellipse gate; the sphere circle guard, N11).
Pins: `tests_unit/s43_type_after_convergence.rs` (seven);
`test-harness` `rigid_motion_sweep::a_line_of_tangency_moved_rigidly_is_the_unmoved_body`.

**Amendment (2026-10-17, compliance matrix M-8 / M-3).** Two corrections.
(1) "§4.3.4 curvature-based polyline refinement … not implemented" is
stale: §4.3.4 (`:576-592`) is PARTIAL — `stage4_construct.rs:2777`
`refine_conic_chain` applies the paper's h / l / α test to periodic conics
(Circle, Ellipse) only; Hyperbola, Parabola and `SurfacePair` chains are
never refined; above `I5_INSERT_CAP` = 4096 the pass stops (since 2026-11-30 the
refinement is made in Stage 4 with no limit and the construct pass's is
deleted, N81); and it steps the
curve's own parameter where the paper optimizes from the two surfaces'
parameter midpoints (equivalent on an exact conic, not on a `SurfacePair`).
(2) The signature covers the closed-form SUBSTITUTION. Its consequences at
tangency — the pair Newton refusing exactly the tangent points the paper
reserves Newton for, and no small-loop tracing — are not covered by it and
are OPEN as **N91**. The §4.2.3 (u,v) coordinates closed form makes
unnecessary (N4 amendment) are covered by it.

### N5 — Stage-1 discretization bypasses the unified §4.1 d_ε-iterate + §4.1.2 CDT framework

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** planar Newell fan `crates/yang-rs/src/stage1_tessellate.rs:2183-2223` (1:1, no
`d_ε` iteration, no CDT); cylinder analytic rim rings (no u-v CDT).

**Paper section:** §4.1 (298-322), §4.1.2 (404-407).

**Current behavior:** planar faces use an exact 1:1 bijection (faithful-by-
exactness for flat patches — no Steiner points needed); the cylinder uses a
2-ring + chord-bound rim sampling; watertightness comes from shared rim rings
rather than per-boundary CDT. Deliberate divergence, acceptable while inputs are
analytic primitives. Distinct from legacy **D9/D10**. (PR-NC1 update: non-convex
and holed *planar* faces now go through a no-Steiner CDT — see **N9** — but the
1:1 / no-`d_ε` property is preserved for the planar scope.)

**Severity:** low. **Remediation:** closure bundled with NURBS support (legacy
**D14** analog). **Sign-off:** candidate (faithful-by-exactness for the analytic
scope).

**Update (2026-10-14, cleanup Phase 1a — `specs/yang_452_refinement_loop.md`
§5).** Stage 1 gains the paper's refinement UNIT as a standing per-face map:
`BRep::face_refine` (face → density multiplier `k`, "the mesh density
increases by 2×" per iteration, `:375-376`), consumed by every rim ring
(`n_seg · k` over the finer incident face), the cylinder chart, the torus
patch and the sphere (`d_ε / k²`), and honored by Stage 0's ring readers.
`BRep::refined_at(faces)` is the §4.5.2 primitive the one refinement loop
(Phase 1c) will drive; nothing reads the map in production yet, so the
corpus is byte-identical. This does not close N5 — the discretization is
still rim rings + per-surface dispatch, not the §4.1 u-v CDT — but the
"rim N is one number per operand" half of the entry is no longer true: a
band between two rims of different `k` is the azimuth zipper's.

**Amendment (2026-10-25, P0045 — the torus band chart's seam cut).** The paper
meshes the untrimmed u-v rectangle and trims it with the boundary curves
(`:294-296`, `:404-407`), so a trim loop crossing the parameter seam costs it
nothing. Our torus BAND chart (`patch_tessellators.rs` `band_seam_bridge`)
instead triangulates one fundamental domain of the band's cover, cut along
two seam bridges, so its contract is that **no bridge touches any trim
loop** — the band's window holes included. The bridge test checked the two
rims as segments but each window only as the meridian line `u ≡ base_x`
against the window's u-interval; the bridge is the segment
`(base_x, v0) → (base_x + dpr, v1)`. P0045 (7 ops, un-minimized index-88
lineage): the left bridge slanted 0.66 in `su` through a 30-point window
whose u-interval `[8.698, 9.350]` excluded its foot `8.534`, and the CDT
declined the crossing ring (`torus patch UV-CDT declined`, the converted
input B-Rep). The bridge is now tested against every period image of every
window edge (closed contact — a bridge through a window VERTEX splits it
too), the fallback that took a window-crossing anchor is deleted (with an
exact test it could only hand the CDT a crossing — `None` now declines
loudly), and each window lands in the period image the ring CONTAINS (the
nearest-to-centre image first, so every passing case is byte-identical).
Not a paper mechanism: it makes the chart honor its own trim contract
inside N5's deviation (per-face trimmed CDT in place of untrimmed-then-trim);
N5 stays DELEGATED. Corpus 357C / 0W / 12E / 5EE / 0T over 374, P0045 ERROR →
CORRECT, zero other moves, zero detail drift. Pin:
`stage1_tessellate::torus_patch_tests::torus_band_slanted_seam_bridge_avoids_a_window`
(fails on the old test).

### N9 — Planar non-convex / holed Stage-1 tessellation uses no-Steiner CDT (spade)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/yang-rs/src/stage1_tessellate.rs` planar dispatch arm
(`:2126`; `tessellate_planar_cdt_face` `:2789` + `planar_outer_loop_is_nonconvex`, renamed
`planar_outer_loop_fan_unsafe` by PR-YR27 2026-06-10, `stage1_tessellate/loop_geometry.rs:145`);
`crates/cherchi-rs/src/triangulation/mod.rs` (`cdt_polygon_with_holes` `:102`,
backed by `spade` v2). Prompt/spec `specs/yang_pr_nc1_nonconvex_cdt.md`.

**Paper section:** §4.1.2 (404-407, CDT) — the §4.4.1 D1-class concern (plain
ear-clipping is forbidden).

**Current behavior:** convex, hole-free planar faces keep the original fan
triangulation (byte-for-byte; `fuzz_boxes` 900/900 unregressed). Non-convex
outer loops (a reflex vertex) and faces with inner loops route to a true
**constrained Delaunay triangulation** with the boundary loops as hard
constraint edges. The CDT is run with the **boundary vertex set only** — it
adds **no** interior Steiner points and never subdivides a boundary edge, so the
output vertex set equals the input boundary vertex set and the planar
`TessellationMap` stays 1:1-on-boundary. This is the **no-Steiner planar
simplification**, analogous to **N5** (faithful-by-exactness for flat patches:
a planar polygon needs no interior density to be represented exactly). Using
`spade` (Rust-native CDT via the `robust` adaptive predicates) rather than
CGAL's CDT mirrors the long-standing D1 implementation-choice note — same
algorithm class, not a behavioral deviation. This **resolves the D1-class
concern for the new kernel's planar Stage-1** (no ear-clipping anywhere).

**Severity:** low (faithful-by-exactness; documented design choice).
**Sign-off:** candidate — sound in-scope simplification (planar faces carry no
chord error, so no `d_ε` densification is warranted).

### N10 — Stage-5 intersection-edge classification gated by on-both-surfaces predicate (PR-YR18)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/yang-rs/src/stage3_ssi.rs` `build_intersection_curves`
(`:768`; the on-both-surfaces gate `:905-923`, before `ssi_rs::intersect`); the mis-attribution
source is `compute_phase_a` (`stage4_correct.rs:1176`; the incidence push `:1229-1240`). Spec
`specs/yr18_intersection_edge_attribution.md`.

**Paper section:** §4.2 / §5.5 (intersection-edge identification) — the paper
identifies an intersection edge from the labeled arrangement's true two-surface
provenance; the new kernel instead derives a two-`InputId` incidence from
per-patch boundary cycles, which can mis-tag a single-surface internal facet
edge as `(surfA, surfB)`.

**Current behavior (this PR — a resolution, not a new divergence):**
`compute_phase_a` pushes a patch's single inherited face surface onto *every*
boundary edge of its cycle, so a seam edge shared by two patches is tagged
`(surfA, surfB)` even when one endpoint lies off one surface. Before PR-YR18
such an edge was handed to `ssi_rs::intersect` and produced a loud
`AmbiguousCurve { matched: 0 }` (the dominant CF1 loud refusal, mis-attributed
there to an "SSI rim-selection gap"). PR-YR18 adds an **on-both-surfaces gate**:
an edge reaches `ssi_rs::intersect` only if BOTH endpoints satisfy
`|signed_distance_to_surface(surf, p)| <= tol` for BOTH attributed surfaces,
reusing the SAME Stage-1 chord band `tol` the selection uses (no widening). A
failing edge is reclassified as a single-surface internal edge and falls through
to the `Curve::LineSegment` fallback. This is a *necessary condition* of the
existing `matched == 1` selection, so it cannot regress correctly-classified
edges; it only removes false `(surfA, surfB)` tags. The cleaner fix would be to
re-tag incidence by the *local incident-triangle* surface (design "A"), or to
consume true mesh-level two-surface provenance from the `LabeledArrangement`
producer (the paper's intent); the predicate gate (design "B") is the surgical
in-place enforcement that leaves the incidence map / PR-YR11 ellipse-relocation
consumer / Stage-4 untouched.

**Deferred follow-up (still LOUD):** analytic-conic SSI support
(`Parabola`/`Hyperbola` for **oblique** cone∩plane cuts). A *true* oblique
cone∩plane edge passes the on-both-surfaces gate (both endpoints on both
surfaces) and then still yields a loud `AmbiguousCurve` because
`curve_contains_point` returns `false` for conics — this loud refusal is
**correct** and deliberately preserved by PR-YR18; resolving it is a separate
increment (see N7 "open for general analytic pairs").

**Severity:** low (resolves a mis-classification → loud-refusal defect; the
residual is the documented conic deferral above).
**Sign-off:** candidate — surgical in-scope enforcement of the stated
intersection-edge invariant; the producer-provenance route remains the durable
target.

**Durable target LANDED 2026-07-30:** `specs/yang_s3_intersection_edge_provenance.md`
inc-1+inc-2 always-on — the arrangement's constraint-edge marks now reach
Stage 3 (`LabeledArrangement::intersection_edges`) and provenance-CONFIRMED
edges bypass this gate via witness selection with certificate-based Stage-4
relocation. The on-both gate remains ONLY as the provenance-less fallback
(sidecar parity, hand-built fixtures — byte-identical there). F0083 + R0063
ERROR→CORRECT, 259C/0W/51E/0T, zero regressions.

**Cost measured 2026-07-29 (strict-validation exposure):** the gate's "cannot
regress correctly-classified edges" claim has a counterexample — a TRUE
intersection edge with ONE drifted endpoint is skipped (the gate's precondition
is the very thing Stage-4 relocation exists to establish), leaving the vertex
silently off-surface: F0083 (v118, 1.914e-3 off `A:Cylinder`, 2.76× tol) and
R0099 (8.651e-2, 2.8% of radius). Six geometric repairs refuted
(`specs/yang_s4_boundary_curve_relocation.md` §14–§17 + the chain lead, killed
at design review by the YR18 fixture itself). **The durable target is now
specified: `specs/yang_s3_intersection_edge_provenance.md`** — arrangement-side
constrained-edge provenance (`group_constraint_segments` /`set_edge_constr`
already compute it) surfaced as `LabeledArrangement::intersection_edges`,
provenance-first classification with this gate retained as the provenance-less
fallback (sidecar parity byte-identical). Yang §4.2.3 is the paper anchor.

### N11 — sphere section `Circle` membership uses a projection-scaled radial band (PR-YR19)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Amendment (2026-12-31, roadmap F4 — an intersection edge is typed after
its points converge; `specs/yang_f4_type_after_convergence.md`).** The Stage-3
site is deleted: `build_intersection_curves` no longer tests a mesh point
against the section circle, so it carries no sphere radius and no radial
factor; a sphere section's edge is typed from its converged points like
any other (pin `a_small_circle_near_a_pole_holds_its_converged_points`:
the flat band refuses the point, the converged point is on the circle).
`curve_contains_point` is a test-only oracle. What stands is the Stage-4
`vert_circle` relocation guard and its per-component bands, which this
entry now names alone.

**Code location:** `crates/yang-rs/src/stage3_ssi.rs` — `curve_contains_point` (`:296`; the
`Circle` arm, plus its caller `build_intersection_curves` `:768` threading
`source_radius`) and `stage4_correct.rs` `stage4_relocate_and_correct` (`:8726`; the `vert_circle`
relocation guard, split into per-component axial/radial bands). Spec
`specs/yr19_sphere_chord_band.md`. Cross-reference **N10** (PR-YR18, the
on-both-surfaces gate that cleared the cylinder mass but only partially cleared
sphere — N11 resolves the residual).

**Paper section:** §4.1 / §5.4 (Stage-1 chord error `d_ε` and the implicit
on-curve membership residual). The paper's `d_ε` bounds the *surface-normal*
tessellation error; it does not separately discuss how that bound propagates
into the *in-plane radial* metric of a section circle when a curved surface is
cut by a plane.

**Current behavior (this PR — a resolution, not a new divergence):** A sphere
mesh vertex within `d_ε` of the sphere *along its normal*, intersected with the
cutting plane, can project to an in-plane radial deviation up to
`(R / r_circle) · d_ε` (`R` = sphere radius, `r_circle` = section circle
radius). Derivation: on the cut plane `|p − C| = √(h² + radial²)`, and
`d/d(radial)√(h² + radial²) = radial/|p−C| ≈ r_circle/R` at `radial = r_circle`,
so `d_sphere ≈ (r_circle/R)·dr`. Before PR-YR19 both membership sites compared
the in-plane radial deviation to a flat `d_ε`, **under-bounding** it: a vertex
genuinely on the section circle within the Stage-1 chord error (and passing the
N10 on-both gate, which uses the correct surface-normal metric) was rejected by
`curve_contains_point` → loud `AmbiguousCurve { candidates: 1, matched: 0 }`, or
by the Stage-4 `circle_residual > d_eps` guard → `OffCurveBeyondChordBand`.
PR-YR19 carries the SAME `d_ε` through the section projection: the in-plane
**radial** band becomes `(R / r_circle) · d_ε` while the **axial**
(out-of-plane) band stays `d_ε` (the cut plane is exact). Surface-type-gated on
a `Surface::Sphere` owner via `source_radius: Option<f64>` — every non-sphere
path (`None` factor) stays byte-for-byte identical. A near-tangent guard
(`r_circle > MIN_FEATURE_SIZE`) fails **closed** (keeps the unscaled band) so the
factor cannot blow up. This is the exact geometric propagation of the same
`d_ε`, not tolerance widening (P9/P10): the band is *derived*, not picked to
pass, and a point off by more than the propagated band still STOPs loudly.

**Why approach (A) (projection-scaled radial band) and not (B)
(surface-distance unification):** `curve_contains_point` also disambiguates the
`matched == 1` selection (e.g. parallel cylinder∩plane two-`Line` candidates). A
curve-independent on-both-surfaces test would test true for *every* candidate,
collapsing `matched` to `candidates` and re-raising `AmbiguousCurve` on
legitimate multi-candidate cases — a regression of the N10 cylinder result.
Approach (A) keeps the per-curve geometric test intact.

**Deferred follow-up (still LOUD):** the **cone** analytic-conic share
(`Parabola`/`Hyperbola` for oblique cone∩plane cuts) is unaffected by N11 and
stays loud (a separate increment; see N7 / N10).

**Severity:** low (resolves a metric-inconsistency → loud-refusal/false-invalid
defect; sphere∩plane only, surface-type-gated).
**Sign-off:** candidate — exact geometric propagation of the existing `d_ε` in
the in-plane radial metric; the producer-provenance route (N10) remains the
durable target for intersection-edge identification generally.

### N12 — Stage-6 face resolution ranks ties by exact-vs-band tier (PR-YR20)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/yang-rs/src/boolean.rs` — the **non-degenerate** branch of
Stage-6 geometric face resolution (the centroid-membership counter; `boolean_once`, PR-YR20 tie-break `:2922`). Spec
`specs/yr20_face_resolution_tiered_tiebreak.md`. Refines **N4** (face provenance
via centroid proximity, not the §4.2.3 barycentric implicit map).

**Paper section:** §4.2.3 / §5.5 (mapping a kept mesh triangle back to its
originating B-Rep face). The paper resolves provenance from the labeled
arrangement's exact per-triangle face attribution; the new kernel instead tests
which input face's surface contains the kept triangle's **centroid** within that
face's Stage-1 chord band `tol_for` (see N4). When two faces of different
curvature share a rim, a triangle exactly on a planar cap can also fall inside
the curved lateral's necessarily-loose chord band → a two-hit tie.

**Current behavior (this PR — a resolution, not a new divergence):** The pre-YR20
rule counted faces whose surface contains the centroid within `tol_for`: exactly
1 → attribute, 0 or ≥2 → `FaceResolutionFailed`. It treated an **exact**
`TAU_WORK` planar hit (`dist = 5.5e-17`) and an **approximate** `d_ε` chord-band
hit (`dist = 7.6e-3`, `tol = 2.4e-2`) as equal weight, so a cap-on-rim triangle
that is genuinely on the cap raised a spurious `n_hits == 2` tie — the dominant
non-cone curved-fuzz refusal. PR-YR20 ranks hits by **tier**: EXACT
(`dist < TAU_WORK`, the centroid lies ON the surface) dominates BAND
(`TAU_WORK ≤ dist < tol_for`). Attribute to the unique hit at the minimum
populated tier; ≥2 at that tier, or no hit at all, still `FaceResolutionFailed`.
`tol_for`, `plane_dist`, the band values, the degenerate-sliver branch, and the
YR18/YR19 intersection-edge path are untouched.

This is the natural generalization of the single-band membership test — each face
still uses its own A14.3 band; we only break ties by the exact-vs-band tier the
centroid satisfies. It is **not** a new looser constant: `TAU_WORK` is the
existing planar tolerance reused as the tier boundary. For an **all-planar input**
every hit is EXACT (planar `tol_for == TAU_WORK` ⇒ `dist < tol_for` ⇒
`dist < TAU_WORK`), the BAND tier is unreachable, and the new rule reduces
**byte-for-byte** to the old "exactly one face within `TAU_WORK`" rule — so the
box fuzz, the m3 coplanar-tie tests, and the yr5c planar-sliver tests are
unaffected and genuine coplanar / multi-solid ties (≥2 EXACT) still STOP loudly.

**Why tier-by-distance and not the `dist/tol`-ratio variant:** a ratio would
distinguish two planar hits at different sub-`TAU_WORK` distances and silently
convert a current planar F3 into an attribution, breaking the all-planar safety
property. Tier-by-distance keeps every planar hit in the same EXACT tier.

**Deferred follow-up (still LOUD):** a **cone** triangle that stops being an F3
tie under N12 simply refuses later for the deferred analytic-conic reason
(`Parabola`/`Hyperbola` for oblique cone∩plane cuts; see N7 / N10 / N11) — cone
`ok_correct` stays 0, which is correct.

**Severity:** low (resolves a mixed exact-planar-vs-curved-band tie →
loud-refusal defect; all-planar inputs byte-identical, single-tier curved/planar
ties unchanged).
**Sign-off:** candidate — tie-ranking generalization of the existing single-band
centroid membership test; the producer-provenance route (N4) remains the durable
target for face attribution generally.

### N13 — PR-CR-AR1 builds explicit+LPI points only; TPI deferred to AR2 (scope correction)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/intersection_points.rs`
(new; `#[cfg(feature = "indirect-predicates")]`). Prompt PR-CR-AR1 ("tri-tri
intersection → implicit points"). C++ reference
`/home/claude/cherchi2022/InteractiveAndRobustMeshBooleans/arrangements/code/intersection_classification.cpp`.

**Paper / source section:** Cherchi 2022 arrangement, `intersection_classification.cpp`
(`checkTriangleTriangleIntersections` cpp:119-280; sign-pattern decoders
cpp:834-925; `checkSingleNoCoplanarEdgeIntersection` cpp:679-730;
`checkVtxInTriangleIntersection` cpp:734-784).

**Prompt-vs-source divergence (this is the deviation):** the PR-CR-AR1 prompt's
literal wording mentions constructing TPI (`implicitPoint3D_TPI`) points in this
slice. **Direct reading of the source contradicts this.**
`intersection_classification.cpp` constructs **only** explicit input vertices and
`implicitPoint3D_LPI` points — three LPI call sites
(`addEdgeCrossEdgeInters` ×2 at cpp:290/324, `addEdgeCrossTriInters` at cpp:358),
**zero** TPI constructions. TPI (`implicitPoint3D_TPI`) is built in
`triangulation.cpp::createTPI` — the **re-triangulation** stage, which the
roadmap assigns to **PR-CR-AR2**.

**Decision (source-faithful, governance "port what Cherchi does — don't invent
mechanism"):** AR1 builds **explicit + LPI only**. TPI is deferred to AR2 where
`createTPI` actually lives. Building a TPI path in AR1 would improvise mechanism
the spec file does not contain. AR1 further restricts to the **generic
non-coplanar transversal crossing** (the clean core):
`checkSingleNoCoplanarEdgeIntersection` (edge-pierces-plane → LPI) +
`checkVtxInTriangleIntersection` (vertex-in-triangle → explicit). Fully-coplanar
pairs (`allCoplanarEdges`, orBA `0 0 0`) and the single-coplanar-edge degeneracy
(`singleCoplanarEdge`, orBA e.g. `1 0 0`, handled in C++ by
`checkSingleCoplanarEdgeIntersections` via jolly points + in-plane edge-edge LPIs)
are emitted with a **classified `Deferred(..)` marker — loud, never silently
dropped** — and deferred to a later slice.

**Secondary note — coarse `point_in_triangle_3d`:** cherchi-rs's
`point_in_triangle_3d` returns `{StrictlyInside, OnBoundary, StrictlyOutside}`,
whereas the C++ needs `ON_VERT*` vs `ON_EDGE*` discrimination to decide explicit
vs LPI. AR1 distinguishes "coincides with an input vertex" (→ explicit) via
**exact coordinate equality** to the three triangle vertices, and uses
`orient3d` sign patterns to decide piercing (→ LPI). **No tolerance — exact
compares only.** A granular `PointInSimplex` port is future work (AR2 may need
`ON_EDGE*` to route the coplanar-edge sub-cases).

**Tertiary note — non-exact `point_in_segment_3d` guard (driver-flagged
post-merge):** the adversary remediation added `point_strictly_inside_segment`
as a **conservative raw-`f64` stopgap** (cpp:688-691; its own doc-comment states
it is "NOT robustly exact"). This is a narrow degenerate guard (a triangle vertex
lying strictly inside the opposite edge → explicit-vertex recording), NOT the LPI
construction itself (which is FFI-exact and on-plane-verified). But it diverges
from the cherchi-rs exact-arithmetic hard rule and partially contradicts the
"exact compares only" claim above. **Fix (AR2/AR3 follow-up):** replace with the
EXACT collinearity predicate cherchi-rs already has (CR1 `points_are_collinear_3d`)
+ an exact between-ness check; do NOT leave raw `f64` in the arrangement core.
**RESOLVED (PR-CR-AR2b Cycle B):** the raw-`f64` guard was replaced by the exact
CR1 collinearity + between-ness predicate. The TPI-handle deferral noted in this
entry is RESOLVED at the routing layer by Cycle C1 (see N15); the TPI
*enforcement* (`createTPI`) remains banked to Cycle C2 / AR3.

**Severity:** low (scope sequencing + two documented coarse/non-exact predicate
workarounds in narrow guards, not a hidden behavioral divergence in the exact LPI
core; all transparently flagged and roadmap-tracked to AR2/AR3). The transversal
core is ported faithfully and reference-checked via the exact on-plane
indirect-`orient3d` oracle.
**Sign-off:** candidate — source-faithful scope split; TPI and the coplanar
point-construction paths are roadmap-tracked to AR2 / a later slice.

**UPDATE — single-coplanar-edge CONTAINED sub-config now CLASSIFIED (this PR):**
`checkSingleCoplanarEdgeIntersections` (cpp:422-657) is now ported for the
**edge-contained** sub-config of the single-coplanar-edge case. When exactly one
edge of one triangle lies in the other's plane (`singleCoplanarEdge`, orBA/orAB
sign triple with two zeros) AND both endpoints of that coplanar edge lie on the
**closed** other triangle (ON_VERT / ON_EDGE / STRICTLY_INSIDE) with NO proper
edge-edge crossing, `classify_pair` now emits the two endpoints as `Explicit`
intersection vertices (placed onto the other triangle's correct edge/interior by
`group_intersection_points`, joined into the symbolic segment by
`group_constraint_segments`) — replacing the loud `Deferred(SingleCoplanarEdge)`.
The whole-arrangement consequence: a contained single-coplanar-edge solid pair
that previously raised `ArrangementError::CoplanarPairDeferred` now builds the
arrangement. New clean-room finer predicates (`predicates::simplex_location`:
`point_in_segment_3d`, `point_in_triangle_3d_loc`, `segment_segment_intersect_3d`,
all EXACT via Shewchuk `orient2d`/`orient3d` + `dashu` betweenness) supply the
ON_VERT/ON_EDGE discrimination the coarse `point_in_triangle_3d` lacked
(resolving this entry's "Secondary note"). Reference parity verified at the
arrangement level (vertex-set Hausdorff-0 vs the C++ `mesh_booleans` sidecar) in
`crates/cherchi-rs/tests/single_coplanar_edge_parity.rs`.

**UPDATE 2 — single-coplanar-edge edge-CROSSING sub-config now CLASSIFIED
(this PR):** the **edge-CROSSING** sub-config is now ported. When the coplanar
edge enters/exits the other (convex) triangle through one of its edges, the
coplanar edge ∩ other-triangle is a single sub-segment `[P, Q]`; each of `P, Q`
is either a coplanar-edge endpoint on the closed other triangle (`Explicit`, the
contained path) or an in-plane crossing of the coplanar edge with one of the
other triangle's edges. The crossing is a new `IntersectionVertex::EdgeEdge { e,
f, jolly, approx }` (the C++ `addEdgeCrossEdgeInters` jolly-LPI, cpp:285-318/
557/589/621): its EXACT coordinates are the line `e` ∩ the plane through
`[f0, f1, jolly]` (geometrically **jolly-INDEPENDENT** — any out-of-plane jolly
gives the same in-plane e×f crossing; the jolly only makes the plane
non-degenerate and only affects the `approx` readback). The jolly is the FIRST
of the four regular-tetrahedron jolly directions (scaled generously relative to
the live edge magnitude) with `orient3d(f0, f1, j, f_other) != Zero`, matching
the C++ `noCoplanarJollyPointID` arg order (cpp:406-418).

`group_intersection_points` interns the `EdgeEdge` as `Lpi { line: e, plane:
[f0, f1, jolly] }` (so it shares one geometric id with any coincident `Explicit`/
`Lpi` via the exact-coordinate interner) and places it on the edge bucket of
BOTH owners — the coplanar edge `e` AND the other-triangle edge `f` (cpp
`addVertexInEdge(e0_id, ..) + addVertexInEdge(e1_id, ..)`), NOT through
`pierced_triangle` (the jolly plane is not a triangle). This resolves UPDATE 1's
"dual-edge placement not yet representable" note. The in-plane proper-crossing
test projects to the dominant-normal plane of the other triangle and uses exact
`orient2d` cross-side signs — avoiding the axis-aligned degenerate-projection
blind spot of the generic 3D `segment_segment_intersect_3d` (which collapses a
coplanar edge parallel to a dropped axis to a point). Reference parity verified
at the arrangement level (vertex-set Hausdorff-0 vs the C++ `mesh_booleans`
sidecar) in `crossing_single_coplanar_edge_arrangement_parity`.

**STILL DEFERRED (loud, P9/P10):** (1) sub-configs where an other-triangle
**vertex lies strictly inside the coplanar edge** (the C++ `tvX_in_edge`
symbolic-segment branches, cpp:545-547/570/602/634) or the coplanar edge is
**collinear / overlapping** with an other-triangle edge — these need the
cross-edge symbolic-segment bookkeeping not constructed here; `classify_single_
coplanar_edge` returns `None` → `Deferred(SingleCoplanarEdge)`. (2) the
**fully-coplanar** (`allCoplanarEdges`, orBA `0 0 0`) case (out of scope; Yang
Stage-0 / M8) → `Deferred(Coplanar)`. Never a guessed result.

### N14 — PR-CR-AR2a point/edge insertion: readable `splitSingleTriangle` with a uniform on-edge check; structural LPI dedup

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/retriangulate.rs` and
`aux_structure.rs` (new; `#[cfg(feature = "indirect-predicates")]`). Prompt
PR-CR-AR2a ("per-triangle POINT/EDGE insertion"). C++ reference
`.../arrangements/code/triangulation.cpp` (`splitSingleTriangle` cpp:189-222,
`splitSingleTriangleWithStack` cpp:225+, `findContainingTriangle` cpp:455,
`fastPointOnLine` cpp:1153).

**Paper / source section:** Cherchi 2022 re-triangulation (`triangulation.cpp`
point-insertion phase, before `addConstraintSegmentsInSingleTriangle`).

**Deviations (three, all source-faithful adaptations):**

1. **Readable `splitSingleTriangle` ported instead of the active
   `splitSingleTriangleWithStack`.** The C++ active path is the stack-based
   variant (a perf optimization that pre-loads all points then walks a custom
   stack); `splitSingleTriangle` (linear-scan `findContainingTriangle` per point)
   is in a commented-out branch but produces the **same output mesh**. AR2a ports
   the readable linear-scan form (simplest to oracle); the `WithStack`/`WithTree`
   perf ports are deferred (the CR12c `Tree` API is already available if/when
   `WithTree` is wanted).

2. **Uniform on-edge check applied to every inserted point, including the first.**
   The C++ `splitSingleTriangle(points)` special-cases the first point with
   `splitTri(0, v)` unconditionally — but this is safe in C++ **only because that
   function receives interior-only points** (`t_points`); on-edge points are
   carried in separate `e0/e1/e2_points` lists and handled by
   `splitSingleTriangleWithStack`. AR2a's `aux_structure` groups interior **and**
   on-edge points and `split_single_triangle` consumes them as **one flat list**,
   so an on-edge point can appear first. AR2a therefore runs
   `find_containing_triangle` + the three `fast_point_on_line` edge tests
   **uniformly for every point** (no `splitTri(0,v)` special-case): on-edge →
   `split_edge` (2 tris, no degenerate fan), interior → `split_tri` (3 tris),
   outside → `RetriangulateError::NoContainingTriangle`. This is the faithful
   adaptation of the C++ semantics to AR2a's unified point list; the load-bearing
   exact covering oracle (dashu `RBig` area-sum + same-sign winding, with LPI
   coords from exact line-plane intersection) would catch any degenerate or
   non-covering result.

3. **LPI dedup by structural generator equality (first slice).** The global typed
   -point set dedups `Explicit` by exact `Point3` equality and `Lpi` by structural
   generator (`line` + `plane`) equality. Exact-coincident LPIs with *different*
   generators (same geometric point, different constructing edge/plane) are NOT
   merged in AR2a — that would need a `coincident`/`lessThan` FFI. Low likelihood
   for transversal inputs; flagged for AR3 if differential parity surfaces a
   merged-vertex mismatch.

**Precursor:** PR-CR-AR2a Cycle 1 added the implicit 2D predicates the location
tests need — `orient2d_xy/yz/zx` + 4-arg `point_in_triangle` — to
`indirect-predicates-sidecar-rs` (CR-IP6b), via `genericPoint` static dispatch
(demand-driven; AR2a is the caller).

**Out of scope (AR2b/AR3):** enforcing intersection *segments* as constrained
edges (`addConstraintSegment`), TPI construction (`createTPI`), cross-triangle
weld parity, and replacing the N13 raw-`f64` `point_in_segment` guard with the
exact CR1 collinearity predicate.

**Severity:** low (readable-over-perf port with identical output; a uniform-check
adaptation forced by — and consistent with — AR2a's unified point list; a
first-slice dedup scope limit). All transparently flagged and roadmap-tracked.
**Sign-off:** candidate — source-faithful insertion port; constraints + TPI +
cross-triangle parity are roadmap-tracked to AR2b/AR3.

### N15 — PR-CR-AR2b Cycle C1 TPI routing: macro dispatch (faithful) + the createTPI STOP (blocking re-scope to C2/AR3)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/retriangulate.rs`
(`#[cfg(feature = "indirect-predicates")]`). Prompt PR-CR-AR2b Cycle C1. C++
reference `.../arrangements/code/triangulation.cpp` (`createTPI` cpp:1007,
`computeTriangleOfSegment` cpp:1041, `computeTriangleOfSegmentInCoplanarCase`
cpp:1076).

**Paper / source section:** Cherchi 2022 re-triangulation TPI construction.

**Resolution (what C1 fixes):** the **N13 TPI-handle deferral is RESOLVED at the
routing layer.** `VertexCoords::Tpi` now flows through the per-base-triangle
re-triangulation as a real, exact `ImplicitPoint3DTpi` handle (nine generators =
three supporting planes), replacing the Cycle-B `sum/9` explicit-centroid
placeholder in `gp()`. Verified by an exact on-three-planes oracle (`orient3d ==
Zero` on each supporting plane, FFI, not float tolerance) plus a pure-`dashu`
3×3 plane-solve cross-check and the AR2a covering oracle. Likewise the **N13
raw-`f64` `point_in_segment` guard was already RESOLVED in Cycle B** (exact CR1
collinearity + between-ness).

**Deviation (faithful):** the C++ dispatches predicates over the runtime
`genericPoint` type tag via hand-enumerated branches; the Rust port uses one
recursive `macro_rules! with_gp!` that destructures `Gp` over the three variants
(`E`/`L`/`T`) and monomorphizes to the identical safe `genericPoint::`-static
wrappers (`point_in_triangle`, `orient2d_{xy,yz,zx}`), generating the full 3^N
(81 for `point_in_triangle`, 27 for `orient2d`) concrete instantiations. Only the
safe static wrappers are called — never `_II`/`_IIII` (segfault on explicit
input, CR-IP6). Behavior-identical to the C++; local-only Tpi handling (no global
dedup), same precedent as the existing Lpi routing.

**BLOCKING re-scope (the STOP, P9/P10) — TPI *enforcement* deferred to Cycle
C2 / AR3:** `createTPI` (the segment-crossing creator) sources the TPI's 2nd/3rd
supporting planes via `computeTriangleOfSegment` (cpp:1041), which queries the
**global** `AuxiliaryStructure::seg2tris` map for a non-coplanar witness triangle
and falls back to a global `jollyPoint` for coplanar cases
(`computeTriangleOfSegmentInCoplanarCase` cpp:1076). The Cycle-B
`ConstraintSegment.source_tri` is a correct local substitute **only** for an
original transversal segment's witness — it does NOT cover mid-recursion
sub-segments' provenance or the coplanar fallback without reintroducing the
global structures (AR3-level state). Per the brief's STOP condition, the
`addConstraintSegment` enforcement core (`findIntersectingElements`,
`boundaryWalker`, `earcutLinear`, the segment-crossing `createTPI`) is re-scoped
to **Cycle C2 / AR3** rather than improvised. C1 lands only Piece 1 (handle
routing); it constructs **no** constraint-enforcement code.

**Severity:** low (a behavior-identical macro for the dispatch; the deferred
piece is explicitly STOP-banked, loud, and roadmap-tracked — no hidden
divergence). The TPI handle is reference-checked via the exact on-plane
indirect-`orient3d` oracle.
**Sign-off:** candidate — source-faithful handle routing; the createTPI
enforcement (global `seg2tris` + `jollyPoint`) is roadmap-tracked to Cycle
C2 / AR3.

### N16 — PR-CR-AR3a constraint enforcement: per-work-item `source_tri` replaces the global `seg2tris`; deep-recursion/coplanar TPI deferred to AR3b

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/enforce.rs` +
`arrangements/gp_dispatch.rs` (both `#[cfg(feature = "indirect-predicates")]`).
Prompt PR-CR-AR3a. C++ reference `.../arrangements/code/triangulation.cpp`
(`addConstraintSegment` cpp:597, `findIntersectingElements` cpp:644,
`boundaryWalker` cpp:806, `earcutLinear` cpp:912, `createTPI` cpp:1007,
`segmentsIntersectInside` cpp:1170, `pointInsideSegment` cpp:1178,
`splitSegmentInSubSegments` cpp:1185).

**Paper / source section:** Cherchi 2022 re-triangulation constraint enforcement.

**Resolution (what AR3a completes):** the N15 BLOCKING re-scope is now resolved
for the in-scope case. The `addConstraintSegment` enforcement core is ported:
already-an-edge flagging; non-crossing enforcement (`findIntersectingElements`
over non-constraint edges + `boundaryWalker` ×2 + `earcutLinear` ×2 +
`add_tri`/`remove_tris` + `set_edge_constr`); and the segment-crossing branch
constructing a real `ImplicitPoint3DTpi` (`createTPI`) where two constraint
segments cross. The **N13 TPI deferral is now fully resolved** (construction at
C1 + enforcement at AR3a). Public surface: `SegmentSpec` / `EnforceError` /
`enforce_constraint_segments` / `enforce_constraints`.

**Deviation 1 (the minimal `TriangleSoup`, faithful substitute):** the C++
`createTPI` sources the crossing planes via `computeTriangleOfSegment`, which
queries the **global** `AuxiliaryStructure::seg2tris`. AR3a replaces that global
state with a **per-work-item carried `source_tri`** plus a `constraint_planes`
`HashMap<(u32,u32), [Point3;3]>` side map keyed by the constraint edge's sorted
vertex-id pair (vertex ids are stable under `add_*`/`split_*`; edge ids are not).
Sub-segments born mid-recursion inherit their parent's plane (a collinear
sub-piece has the same supporting plane), so the original-transversal X-crossing
— and, empirically, the two-independent-crossings case, which resolves the second
crossing's plane from the first crossing's recorded sub-edge planes — is handled
with directly-available planes, no global structure.

**Deviation 2 (EE-bool asymmetry repair, faithful) — RESOLVED at PR-CR-M7c:**
`point_inside_segment` used to query the FFI `pointInInnerSegment` in **both**
endpoint orders and OR them, because the sidecar's `lessThanOnX/Y/Z`
explicit-explicit branch (`implicit_point.hpp:73/83/93`) returns a C++ `bool`
(0/1, never −1), making the single call endpoint-order-sensitive for explicit
segments. The clean-room native `point_in_inner_segment_indirect`
(`predicates::indirect`, PR-CR-M7b) is symmetric in `v1 ↔ v2` by construction
— every comparator arm, including explicit-explicit, is a true signed
−1/0/+1 — so the M7c consumer swap collapsed the fwd||rev pair to ONE call
with identical semantics (the FFI EE bool-quirk has no production call path
anymore; it remains documented in the dev-only sidecar smoke tests and is
mapped explicitly in `tests/indirect_catalog_ffi_parity.rs`). Relatedly, the
native orient3d uses the Shewchuk sign convention — the MIRROR of the FFI's —
which is an internal convention, not a deviation: both M7c production uses
(inside_out straddle / behind-seed-plane tests) are sign-relative and
annotated per-site.

**STOP walls deferred to AR3b (P9/P10):** `computeTriangleOfSegment`'s global
`seg2tris` sourcing and the coplanar `jollyPoint` fallback. A sub-segment that
loses its directly-available `source_tri` surfaces as
`EnforceError::SourcePlaneUnavailable`; a non-general-position three-plane TPI
surfaces as `EnforceError::DegenerateTpi` (guarded by an exact `dashu` 3×3
normal-determinant check). Neither is hit by the in-scope corpus; both are loud,
roadmap-tracked errors rather than improvised fallbacks.

**Deviation 3 (pure move):** the `Gp`/`backing`/`gp`/`with_gp!`/`dispatch_*`
toolkit was factored out of `retriangulate.rs` into `gp_dispatch.rs` and reused
by both `retriangulate` and `enforce` — no behaviour change (retriangulate suite
unregressed).

**Severity:** low — source-faithful enforcement; the deferred global/coplanar TPI
is loud (typed errors) and roadmap-tracked; both deviations are behavior-identical
to the C++ on the real (implicit-point) path. Oracle is structural + EXACT
(`orient3d == Zero` on 3 planes; pure-`dashu` covering), per the parity-oracle
correction (no standalone C++ arrangement binary; full parity at BL3).
**Sign-off:** candidate — source-faithful enforcement core; global conforming
soup + global `seg2tris`/coplanar `jollyPoint` TPI roadmap-tracked to AR3b.

### N17 — PR-CR-AR3b coplanar/single-coplanar-edge: defer ONLY a real intersection AR1 cannot construct; benign touches pass through

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/soup.rs` —
`deferred_pair_must_defer` / `coplanar_tris_overlap` /
`single_coplanar_edge_introduces_geometry` (step 7 of `mesh_arrangement`).
Prompt PR-CR-AR3b. C++ reference `.../arrangements/code/triangulation.cpp`
(`checkSingleCoplanarEdgeIntersections`) + the coplanar-triangle handling in
`solve_intersections.cpp`.

**Paper / source section:** Cherchi 2022 arrangement of coplanar / edge-coplanar
triangle pairs.

**Deviation:** AR1 (`classify_all`) returns `Deferred(Coplanar | SingleCoplanarEdge)`
for **every** coplanar-or-edge-coplanar pair, because the native arrangement does
not (yet) implement the C++ `checkSingleCoplanarEdgeIntersections` in-plane
resolution path. Rather than loud-defer *all* of them (which would reject every
valid solid, whose adjacent faces share coplanar edges), AR3b adds an EXACT,
tolerance-free triage: a deferred pair is surfaced as
`ArrangementError::CoplanarPairDeferred` **iff** it introduces real geometry AR1
cannot construct —
- **Coplanar pair:** the two triangles overlap in **positive area** (exact 2D
  test); edge-/vertex-only touches (a solid's adjacent or co-planar faces) are
  benign and pass through.
- **SingleCoplanarEdge pair** (non-coplanar): the coplanar edge passes through
  the other triangle's **strict interior** or **properly crosses** one of its
  edges in the shared plane; a boundary/shared-edge touch is benign.

This matches the C++ reference outcome (benign coplanar adjacency does not
generate intersection geometry) while keeping the genuinely-unhandled cases
**loud** (P9/P10), roadmap-tracked to the §4.5.5 2D-Boolean pre-pass at **M8**.
The `SingleCoplanarEdge`-through-interior loud-defer branch is pinned end-to-end
by `adversary_coplanar_edge_through_interior_is_loudly_deferred`.

**Severity:** low — the pass-through is EXACT (no tolerance, no fixture special
case) and behavior-identical to the C++ on benign coplanar adjacency; the
unhandled positive-area / interior-crossing cases are loud typed errors deferred
to M8. **Sign-off:** candidate.

**2026-09-22 addendum.** The corpus no longer has a customer for this
deferral: F0064 converts and F0072 advances past Stage 0 once the Stage-0
propagated split table orders by RESOLVED position (spec
`m8_stage0_multiclass_cavity_arm.md` §19). The deferral itself is unchanged
and stays the loud wall for any coplanar overlap the §4.5.5 overlay does not
resolve.

### N18 — PR-CR-AR3b exact-coordinate canonicalization welds coincident implicit points across triangles

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); recommended default applied (batch A). N5 reopens if NURBS/Bézier support is ever scheduled.

**Code location:** `crates/cherchi-rs/src/arrangements/soup.rs` —
`canonicalize_points` (step 8 of `mesh_arrangement`). Prompt PR-CR-AR3b. C++
reference: the global vertex identity maintained by
`AuxiliaryStructure` / `mergeDuplicatedVertices` over the arrangement's point set.

**Paper / source section:** Cherchi 2022 global arrangement point identity (one
geometric point ⇒ one vertex id across all incident triangles).

**Deviation:** the same geometric intersection point can be interned via
**different generator tuples** (e.g. an LPI from triangle `t`'s edge vs a TPI from
the three-plane crossing on triangle `u`), yielding structurally-distinct
`VertexCoords` that are nonetheless the *same* point. The C++ keeps a single
global vertex identity; the native port reaches the points per-pair first, so
AR3b adds a post-grouping pass that canonicalizes the interned points by **EXACT
geometric coordinates** (pure-`dashu`, rewriting only `.coords`, preserving
length and indices so segment-endpoint ids stay stable). Coincident LPI/TPI
points then weld to one identity downstream (re-triangulate / enforce / global
weld), so a shared intersection vertex is not duplicated across the two incident
base triangles.

The weld is **anti-over-weld safe**: it collapses only points equal under EXACT
coordinate comparison; genuinely-distinct intersection points stay distinct
(pinned by the N18 dedup adversary test). NOT a tolerance-based merge.

**Severity:** low — EXACT coordinate equality (no epsilon); restores the C++'s
global one-point-one-id invariant the per-pair construction order would otherwise
break. Oracle: structural + EXACT (conforming soup + implicit-points-welded
invariants; anti-over-weld adversary). **Sign-off:** candidate.

**AR3c amendment (2026-06-10) — interning is now geometric at SOURCE.** The
post-hoc `canonicalize_points` pass ran AFTER `group_constraint_segments`, which
was too late: a pair whose intersection-segment endpoint lies ON an edge of the
pierced triangle can be re-derived under the swapped pair presentation with
DIFFERENT generator tuples (AR1's `li.size() > 1` early-out fires in only one
direction), so structural interning over-counted to 3 ids for 2 geometric
points and the `ids.len() != 2` guard SILENTLY dropped the pair's constraint
segment from BOTH triangles — making `mesh_arrangement` input-order-DEPENDENT
on closed intersection loops (4 of the through-cut's 16 fence edges unrealized
under reversed/swapped presentations → BL1 flood leaks, 6 patches → 2).
PR-CR-AR3c folded the exact-coordinate identity INTO the interner
(`aux_structure.rs::PointInterner`, keyed by pure-`dashu` exact rational
coordinates with the first-encountered tuple as representative, mirroring the
C++ `aux_structure.cpp:230 addVertexInSortedList` / `genericPoint::lessThan`
exact-geometric global vertex list), and `group_constraint_segments` resolves
endpoints by the same geometric keying. `canonicalize_points` was removed as
redundant. A `Transversal` pair resolving to >2 distinct GEOMETRIC endpoints is
now a loud typed error (`ConstraintSegmentError::TooManyGeometricEndpoints` →
`ArrangementError::TransversalEndpointOvercount`, mirroring the C++
`final_check` assert); 0/1 endpoints remain legitimate no-segment cases.
Oracles: `aux_structure::ar3c_tests` (minimal pair-order anchor),
`soup::ar3c_tests` (stage-level + end-to-end presentation invariance), and the
un-ignored `adversary_b_generated_ray_permutation_invariance` witness.

### Batch B — reference-bug corrections and port-robustness upgrades (N19–N24)

These deliberately do NOT reproduce bugs/quirks found in the Cherchi C++ reference; each records the reference behavior and why ours differs.

### N19 — PR-CR-BL2 ray perturbation: one coherent offset per attempt; winner-less events skip (C++ early-break quirk + `-1` semantics)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

`perturbRayAndFindIntersTri` (booleans.cpp:1016) has an early `break` that,
once any offset has produced a hit, mixes hits gathered under DIFFERENT
perturbed rays and sorts them with the last ray. The port evaluates one
offset fully (all candidate triangles under one coherent perturbed ray),
sorts that offset's hits, and returns the nearest — the evident intent.
A winner-less event (all 8 offsets graze — tangential configurations such
as a ray running exactly along an input edge line) contributes NO parity
crossing and is skipped, matching the C++ `if(winner_tri != -1)` call
sites; the port's original fatal `PerturbationExhausted` error was wrong
on valid grazing input (adversary BUG-2/BUG-3) and was removed. Note the
C++ itself can index an empty vector here (booleans.cpp:1048, UB) when
every perturbed hit lies behind the origin; the port returns None.

### N20 — PR-CR-BL2 in/out: ray-parameter-ZERO hits are discarded (C++ keeps them and mislabels point-touch inputs)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

`sortIntersectedTrisAlongX/Y/Z` (booleans.cpp:1190) discards only hits
STRICTLY before the ray origin (`lessThanOn* < 0`); a hit at parameter
exactly zero — the origin lying ON another input's surface — survives and
its back-face orientation classifies the patch as inside, which is wrong
for tangential touches (a point-touching tetra pair labels the touching
solid "inside" the other; adversary BUG-1, silent-wrong class). The port
discards `<= 0`. Justification (principle over literal): a ray origin can
lie on another input's surface only TANGENTIALLY — a transversal origin
would sit on an intersection curve, making it a BL1 border vertex, which
ray-origin selection excludes — and a tangential t=0 hit crosses nothing.
The C++ behavior on these measure-zero configurations is a reference
defect, not a semantic to preserve; full-corpus parity (BL3) is unaffected
away from touch configurations.

### N21 — PR-KV4-F1 in/out: rational-ray fallback where the C++ exits ("requires exact rationals")

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

`findRayEndpoints` (booleans.cpp:504) has two f64 origin strategies: an
explicit non-border patch vertex, else a generated ray from a patch
triangle's approximated centroid validated by exact straddle/strictly-
inside predicates. When both fail the C++ prints "WARNING: the arrangement
contains a fully implicit patch that requires exact rationals for
evaluation. This version of the code does not support rationals…" and
`std::exit(EXIT_FAILURE)` (booleans.cpp:578).

The port implements the missing branch (`rational_ray_inner_label`,
`labeling/inside_out.rs`): the patch origin is the EXACT rational centroid
of a patch triangle (explicit coords are exact f64→RBig; implicit coords
from the exact lambda tier) — strictly interior by positive exact area, so
the border restriction does not apply — and the axis-ray crossing
parameter, strictly-inside test, hit ordering, and nearest-hit orientation
rule (`inner ⇔ n_k > 0`, the exact-domain reduction of the f64 path's
`orient3d(tv, v1) == Negative`) are evaluated in pure rational arithmetic
over ALL `in_tris` (no octree — the fallback fires only on pathological
patches). Exact grazes retry the next axis (X→Y→Z); exhaustion is the loud
typed `RationalRayDegenerate`. Set semantics mirror the f64 sort: equal
exact parameters collapse to the first in ascending triangle order, and
`t ≤ 0` hits are discarded (N20 included).

Trigger class: sub-f64-resolution NEEDLE patches — an input edge piercing
a triangle femto-close to its corner mints an intersection point below one
ulp from an existing vertex (chained oblique planar inputs, the F0016
corpus family). Every explicit vertex of such a patch is a border vertex
and its f64-approximated triangle is too thin for any f64 segment to pass
strictly inside, so the C++ would exit on real Waffle corpus geometry.
Parity note: no differential target exists for this branch (the reference
terminates); correctness is carried by the needle-fixture oracles
(`inside_out.rs` Oracle #6), the orientation-convention pin test, and the
F0016-family corpus flips (5 cases → SUPPORTED_CORRECT).

### N22 — Stage-6 degenerate-arrangement children: fold-sliver exclusion + loop T-subdivision

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

Yang 2025 §4.5 topology extraction assumes clean same-face regions. The exact
mesh arrangement, however, keeps ZERO-AREA shim slivers along shared collinear
solid-edge chains (they pair their edges into the watertight result, so
dropping them would break edge pairing). The paper does not treat these
degenerate children. When `canonicalize_vertices_to_planes` aligns chained-
output vertices onto exact plane intersections, a parent input triangle's CDT
can emit such slivers with sign-of-zero winding that DUPLICATES a real
triangle's directed chord edge, folding the Stage-6 boundary walk into a
spurious `NonManifoldOutput` (measured F0016 Extrude-3 union; spec
`specs/yang_stage6_sliver_topology.md`).

Deviation (both parts Stage-6-local, no geometry moved, no tolerance invented):

- **Fold-sliver exclusion** (`patch_fold_slivers`, `patch_boundary_cycle`): a
  degenerate sliver (2·area < MIN_FEATURE_SIZE², the shared A14.3 threshold)
  whose sign-of-zero winding duplicates another patch triangle's directed edge
  (directed multiplicity ≥ 2) carries no information and is excluded from
  boundary derivation. A degenerate sliver whose edges instead pair
  anti-parallel with their neighbours — a femto-twin membrane welding two
  coincident vertices — is NOT a fold and is KEPT (excluding it would promote a
  legitimately-interior real edge to a false boundary and diverge from the C++
  reference arrangement, which does carry the membrane). This distinction is
  what keeps curved / twin output at reference parity.

- **Loop T-subdivision** (`subdivide_loops_at_shared_vertices`): after boundary
  cycles are built, a fold-sliver-bearing patch's un-subdivided chord (a,b) is
  split at every output vertex lying STRICTLY on segment a–b (pure rational
  collinearity + betweenness) that is used by some other output loop, so every
  segment of the shared solid edge is used by exactly two directed loop edges.
  This mirrors, at the B-Rep level, the render-side hybrid oracle's T-junction
  subdivision (`test-harness subdivide_t_junctions`).

Parity note: excluding a zero-area triangle from BOUNDARY derivation is not a
tolerance decision — the sign-of-zero winding is combinatorially arbitrary.
Corpus-improving (F0016/F0024 canon-wired and F0022 unwired flip
non-2-manifold ERROR → 9-oracle Passed); every non-sliver output is
byte-identical (A no-ops without a fold sliver; B no-ops without an on-segment
foreign vertex).

### N23 — Patch-label flood tolerates COMPATIBLE (subset) labels at coplanar-sheet borders; DISJOINT stays loud

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

Cherchi 2022 `computeSinglePatch` (booleans.cpp:426) floods triangles across
manifold edges into a patch and, in debug builds, asserts
`labels.surface[t_id] == ref_l` (seed's surface label). Our port
(`labeling/patches.rs::compute_all_patches`) hardened that debug `assert` into
a production `Err(PatchError::LabelMismatch)`. That is STRICTER than the release
reference: the shipped `mesh_booleans` binary is NDEBUG (assert compiled out),
so on a coplanar boolean it floods across the manifold border between a merged
`[A,B]` overlap sheet and the single-input `[A]` region it extends, and the
patch simply keeps the seed's label (`labels.surface[*patch_tris.begin()]`,
booleans.cpp:629). This false-rejected the R0046/R0088/F0063 class
(`specs/cherchi_patch_label_tolerance.md`, task #14) — measured by reference
parity: C++ SUCCEEDS on R0046's exact post-Stage-0 meshes (same 210-triangle
arrangement, 5 patches, patch 0 mixes 108 `[A]` + 8 `[A,B]` triangles) where our
port asserted. The `[A,B]` sheet's border to the `[A]` region is a 2-incident
MANIFOLD edge because the B-side coincident triangles are dedup'd into the
sheet, so the flood legitimately crosses it.

Deviation — L2a/L2b split (patch-label check, `patches.rs`):

- **L2a (tolerate compatible):** when a flooded triangle's canonical surface
  label is COMPATIBLE with the seed's (one set ⊆ the other — the `[A,B]` sheet
  extending `[A]`, either direction), continue flooding and keep the seed's
  label. This matches the RELEASE reference exactly on the measured class.
- **L2b (disjoint stays loud):** when the labels are DISJOINT (neither ⊆ — e.g.
  `[A]` vs `[B]`), keep the loud `Err(LabelMismatch)`. This is deliberately
  STRICTER than the release reference (which silently mixes): a disjoint label
  across a manifold edge is a genuine arrangement corruption, and the safe
  direction under crate P9 doctrine is to stay loud (the debug-build C++ would
  assert here too). Documented as a knowing, safe-direction deviation from
  release C++.

Correctness burden (not a tolerance hack): the mixed patch's label feeds only
the per-patch ray-cast in/out (BL2); coplanar `[A,B]` keep decisions are made by
the per-triangle rules (booleans.cpp:1430/1468), independent of the patch label
(`propagateInnerLabelsOnPatch` writes `inside`, never `surface`). Validated by
sidecar output parity on the R0046-class fixture (I1) plus the full assay
(0 WRONG, no SUPPORTED_CORRECT lost). Non-coplanar arrangements are
label-homogeneous and byte-identical (L1). Precedent: N20 (C++ release-behavior
analysis); the deviation-policy memo (`cherchi_rs_cpp_deviation_policy`).

### N24 — orient2d/orient3d: exact-rational zero-certification (Shewchuk underflow hole)

**State:** **PERMANENT** (user-signed 2026-10-27). The user read the case — Shewchuk 1997 §2.1 (`refs/text/shewchukrobustr.txt:203-208`) excludes underflow from the adaptive predicates' exactness guarantee, while Cherchi 2020 §3–§5 and Cherchi 2022 §5 assume exact orientation signs on near-degenerate geometry; this entry re-evaluates only a 0.0 result in exact rational arithmetic and leaves every nonzero sign untouched, so it makes the code meet the papers' assumption — and answered, verbatim: *"accept n24"*. Earlier state: DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C").

**Where:** `cherchi-rs/src/predicates/orient.rs` (`orient3d`, `orient2d`), and all explicit `orient2d` consumers routed through `predicates::orient2d`: `cherchi-rs/src/predicates/collinearity.rs` (`points_are_collinear_3d`), `cherchi-rs/src/predicates/point_in_triangle.rs` (`point_in_triangle_3d`, `point_in_triangle_2d`), and `cherchi-rs/src/predicates/simplex_location.rs` (`orient2d_sign`) (UL-04 hardened 2026-10-27 — zero raw `geometry_predicates::{orient2d, orient3d}` calls remain in `cherchi-rs` outside `orient.rs`).
**C++ behavior:** the reference (and our former wrapper) trusts the
Shewchuk-style adaptive predicate's 0.0 as a certified Zero. Shewchuk's
exactness guarantee explicitly excludes UNDERFLOW: a determinant whose true
magnitude lies below the subnormal floor collapses to exactly 0.0 in the
expansion arithmetic.
**Measured trigger (KV9-F1, spec `kv9_f1_tangency_inout_labels` §2a):** the
steinmetz in/out ray's entry graze on a femto-skewed azimuth-π lateral edge.
All 8 ULP-perturbed rays produced true determinants ≈ 0.36·5e-324 —
underflowing to a FALSE Zero — so the graze resolver dropped a real
crossing, flipped the patch parity, and the boolean silently discarded ALL
of input B (the C++ escapes on this fixture only by making different
ray/vertex choices; the hole is present there too).
**Port behavior:** an adaptive tier may certify NONZERO signs; only exact
arithmetic certifies Zero. A 0.0 adaptive result is re-derived in dashu
rationals (identical formula orientation — `det[a−d, b−d, c−d]` /
`(b−a)×(c−a)` — preserving the Shewchuk sign conventions). Nonzero adaptive
results are returned untouched, so every non-degenerate call is
byte-identical; truly-degenerate inputs still certify Zero (now soundly).
**Exactness direction:** STRENGTHENING (never diverges from the true sign;
diverges from the C++ only where the C++ is unsound under underflow).
**Oracles:** `orient.rs` group-0 unit tests (measured 4-point fixture +
2D analog + true-coplanar guard) + UL-04 subnormal pins (`collinearity::tests::n24_subnormal_area_triangle_is_not_collinear_and_survives_soup_prep`, `point_in_triangle::tests::n24_subnormal_area_triangle_classifies_interior_and_outside`, `simplex_location::tests::n24_subnormal_area_triangle_and_segment_locations`); full cherchi suite + 18/18 sidecar
arrangement parity + fuzz differentials + full assay unchanged.

**Amendment (2026-10-27, cost — the re-check is gated by Shewchuk's own
range).** UL-04 (N99's commit) routed every `orient2d` in `collinearity.rs`,
`point_in_triangle.rs` and `simplex_location.rs` through this wrapper. CAD
inputs are full of exactly collinear / coplanar configurations, so the
rational re-derivation ran on most calls: measured on F0072 (release,
`single_case`, `CHERCHI_TIME_PROBE=1`) cherchi `classify` went 0.51 s →
4.50 s per boolean and the case 518 s → 949 s; the debug suite roughly
doubled and CI `Rust tests` hit its 120-min limit on every push after N99.
Fix, with no change to what is certified: Shewchuk 1997 §2.1
(`refs/text/shewchukrobustr.txt:203-208`) proves the adaptive predicates
neither underflow nor overflow when every input has a binary exponent in
[−142, 201]; inside that range the adaptive 0.0 is already exact. The
wrapper now re-derives a 0.0 in rationals only when some coordinate is
outside the range (subnormal, tiny, huge — every measured N24 case: the
5e-324 ray, the 1e-200 triangles). `orient.rs`
`inputs_within_shewchuk_range`; pins
`shewchuk_range_gate_reads_binary_exponents`,
`in_range_zeros_agree_with_the_rational_tier`, and the existing
out-of-range N24 pins unchanged.

---

<!-- 2026-07-12 catch-up (task #150): entries N25–N35 backfill the M8 coplanar,
KV6 revolve, and Stage-4 junction campaign (tasks #131–#146) that landed between
commit d7da34ae and HEAD 3568db09. Per the 2026-07-12 governance amendment,
deviation entries are MERGE BLOCKERS per increment; these are the retroactive
records for increments that shipped before the amendment. Anchors verified by
`grep -n` at HEAD; any anchor that could not be confirmed is flagged inline as
"(anchor unverified — flagged in 2026-07-12 catch-up)". Several of these are
faithfulness *improvements* or new-capability constructors, not divergences —
each entry states its deviation status explicitly. -->


### Batch B — design decisions and extensions beyond the paper (N25–N37)

### N25 — Stage-0 §4.5.5 generalized to n-ary plane groups + tessellated (disc/annular/mixed) faces

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage0/nary.rs` — `build_plane_groups` (`:53`,
connected components of the coplanar-pair graph), `PlaneGroup` (`:41`),
`overlay_nary_group` (`:142`); pure-line class wall probes at `:189`
(`nary-face-unsupported`) / `:217`,`:226` (`nary-mixed-orientation`); tessellated
class in the same file — `face_polygon_2d_tessellated` (`:262`),
`rim_chord_ctxs`/`mixed_chord_ctxs` (`:401`/`:392`), disc/annular gates (`:396`/`:397`),
sub-floor shared-mint collapse (`:481`), crossing propagation (`:726`,
`collect_rim_crossings` `:745`, `collect_mixed_crossings` `:737`), the B6 loud wall
`annular-hole-rim-crossing` (`:196`). Dispatch from `stage0/mod.rs`:
`build_plane_groups(&scan.cross)` (`:248`), per-group loop (`:308`),
`overlay_nary_group(` call (`:313`), typed wall `CoplanarFacesUnsupported` (`:205`).

**Mechanism:** §4.5.5 coplanar preprocessing formerly handled exactly one
coplanar A×B face pair; a face appearing in more than one pair tripped a loud
wall. This lifts that wall by grouping coplanar cross-pairs into PLANE GROUPS
(connected components joined by a shared face) and running ONE exact-rational
2D overlay per group (side A = all its A faces, side B = all its B faces) so a
repeated face is segmented against the union of its partners in a single
consistent triangulation. A 1-pair group runs the historical 1×1 path
byte-identically. Slice g (task #132) extends the group overlay from
pure-`LineSegment` faces to the DISC / ANNULAR / MIXED Line+Arc tessellated
classes the 1×1 path already supported, wiring exact Stage-1 rim rings, on-circle
chord-mint contexts, sub-floor shared-mint collapse over every group rim circle,
attribution-scoped per-face override triangulations, and per-face crossing
propagation into the laterals. A disc-rim × annular-hole-rim strict crossing
stays the loud 1×1 wall, applied pairwise across the group.

**Paper section:** faithful implementation of §4.5.5 "Handling coplanarity"
(`refs/text/yang2025_hybrid_boolean.txt:718-751`) — the set-level
A-only/B-only/overlap segmentation of the shared plane, generalized from a pair
to the connected group. NOT a divergence.

**Tolerance decisions:** none new. Per-pair detection uses the pre-existing YR24
weld band; no epsilon is introduced (mints are closed-form circle∩line / radial
projection). The volume oracle allows a 6% chord band for Stage-1 rim sag.

**Oracles:** e2e `crates/yang-rs/tests/m8_bridge_nary_overlay.rs`
(`narrow_bridge_union_is_genus1_frame` χ=0, `..subtract_leaves_u_exactly` χ=2,
`..intersect_is_empty`, `user_bridge_union_is_genus1_frame`);
`m8_nary_tessellated_overlay.rs` (`flush_pocket_subtract_and_union_partition`,
`plain_flush_pocket_still_succeeds`, `group_with_crossing_and_contained_rims_succeeds`,
`single_boss_crossing_1x1_regression`); engine unit `yr25_coplanar_overlay.rs`
(`nary_two_towers_vs_spanning_bridge`, `nary_singleton_delegation_is_bit_identical`,
`nary_overlapping_same_side_inputs_are_loud`). Assay: **C0101** pinned
`SupportedCorrect` (`assay_kv2.rs:1203`). **R0046** (slice-g driver) is NOT
explicitly pinned in `assay_kv2.rs`; the spec anticipates it lands CORRECT or on
the deeper `rim-lateral-none` torus-lateral wall (N28), and the catalog line
`R0046 — FAIL` appears stale relative to the current baseline (anchor unverified
— flagged in 2026-07-12 catch-up).

**Deviation status:** faithful §4.5.5; design decision = plane-group
partitioning. No sign-off required.

**Amendment (2026-11-17): the n-ary sub-floor shared-mint collapse is a 3D `MIN_FEATURE_SIZE` rule.** "Tolerance decisions: none new" holds for the constant, not for its use. `stage0/nary.rs:619-651` groups the minted vertices of each rim slot greedily by 3D distance `< MIN_FEATURE_SIZE` and moves every member onto one target (the crossing mint if any). The 1×1 path replaced that 3D criterion with the 2D pre-image test `mint_group_admits` (`stage0/mesh_build.rs:228`) and atomic `CollapseGroups` revert (N118), because the 3D rule rewrote chain topology; the n-ary path keeps the older form, and its fold revert (`nary.rs:754-774`) is per vertex (N115). Aligning `nary.rs` with the 1×1 path is F6 work, carried with N115 and N118.

### N26 — Overlay f64-emission fused collapse (§4.5.5 identical-mesh at rounding resolution)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/coplanar_overlay.rs` — published `fused`
map (`:190`), step-6 emission gate (`:604`), `CollinearSliver` trigger
(`:664-670`), `fused_emission_repair` call (`:674`) and def (`:923`), loud
`RoundingCollapse` fallback (`:695-697`), eligibility ceiling `tau2` (`:935-937`),
candidate sort by exact squared length (`:995`), ceiling test `if len2 >= &tau2`
(`:999`), survivor selection (`:1006-1012`), exact link/fold validity gate (`:1021`+).

**Mechanism:** at the overlay's f64 emission gate, when a triangle of three
distinct EXACT vertices rounds to a degenerate/collinear f64 image
(`CollinearSliver`), a constrained-edge-collapse repair runs instead of failing.
Worklist = non-`Positive` triangles ascending; each tries its edges in ascending
exact squared-length order (lexicographic tie-break). An edge is eligible only if
its exact squared length is below the ceiling (real-scale slivers stay loud). The
survivor is the input-loop vertex over a minted arrangement vertex, else the
smaller overlay index, keeping its OWN exact bits (never an average — the KV15b
precedent). A Hoppe-style link/fold validity gate remaps loser→survivor over all
live triangles in exact arithmetic: index-degenerate triangles are dropped, every
other remapped triangle must retain strictly positive exact area or the candidate
is rejected. A full pass committing nothing while a sliver remains ⇒ loud
`RoundingCollapse`. Publishes `fused: BTreeMap<u32,u32>` (fully resolved
loser→survivor). No-sliver inputs are byte-identical, `fused` empty.

**Paper section:** serves the §4.5.5 identical-overlap-mesh requirement
(`...txt:718-751`) at f64 resolution — coincident-rounded boundary chains must
fuse to keep both models' meshes identical. Method references [#51] Hoppe 1996
(edge collapse + link/fold) and [#52] Hobby 1999 (snap-rounding) are supporting,
not Yang sections.

**Tolerance decision (design choice, logged):** the fusion eligibility CEILING is
`TAU_MODEL` (`1e-7`, `crates/cad-primitives/src/lib.rs:23`), applied squared
(`tau2`, `coplanar_overlay.rs:935-937`). This is deliberately a fail-closed
ceiling on what MAY fuse, NOT a trigger (the trigger is exact f64 degeneracy) and
NOT `MIN_FEATURE_SIZE` (the R0091 revert lesson). Sign-off rationale: fusing only
sub-`TAU_MODEL` exact separations cannot merge a real feature.

**Oracles:** `crates/yang-rs/tests/m8_overlay_femto_slab_emission.rs`
(`c0048_mirrored_rim_slab_repair` verbatim C0048 pair, `synthetic_femto_slab_fuses`,
`needle_only_overlay_byte_identical_legacy`, `supra_tau_collinear_stays_loud`,
`fusion_survivors_prefer_input_loop_vertices`, `femto_slab_coexists_with_supra_hole_feature`,
`fused_output_is_finite_and_nondegenerate`, `nan_and_degenerate_inputs_rejected_before_gate`);
`yr25_coplanar_overlay.rs::rounding_stress_subresolution_sliver_fuses`. Assay:
F0067/C0048/R0053 leave the `RoundingCollapse` wall for their next honest wall
(C0048 → the kernel-v2 rim-override refusal that N27 retires; C0048 remains
`Unsupported(CoplanarBoolean)` pinned at `assay_kv2.rs:1169` — **superseded:** C0048 converted in the M8 campaign and is pinned `SupportedCorrect` at `assay_kv2.rs:1232`, noted 2026-10-17). F0067/R0053 have no
explicit assay pin (anchor unverified — flagged in 2026-07-12 catch-up).

**Deviation status:** faithful §4.5.5 with a documented fail-closed tolerance
ceiling. Design decision, no separate sign-off.

### N27 — Stage-1 rim-override merge onto a coinciding uniform sample (producer/consumer of N26)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7; scope widened to `Curve::Ellipse` 2026-10-27, F6 — re-adjudication home: roadmap F5) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage1_tessellate.rs` —
`stage1_tessellate_with_rim_overrides` (`:91`), `stage1_tessellate_inner` (`:330`),
`inserted_rims` set (`:525`). Full-rim site: `uni_step`/`merge_tol` (`:966-967`),
coincidence test (`:1009-1010`), seam (k=0) B-Rep guard (`:1012-1026`), same-slot /
already-merged handling (`:1051-1081`), TAU_MODEL identity check `d2 >= tau*tau`
(`:1038-1050`), MERGE bit-replace `slots[k_slot] = (…, RimSlot::Override(pt))`
(`:1086`). Arc-chain site: `uni_step`/`merge_tol` (`:803-804`), `k_near` (`:840-841`),
endpoint/seam refusal (`:843-855`), same-slot conflict (`:859-867`), identity ceiling
(`:880`), real-scale refusal (`:881`).

**Mechanism:** a rim-crossing override point (the fused boundary point from N26)
that angularly COINCIDES with an interior uniform rim Steiner sample (slot k≠0)
and is a sub-`TAU_MODEL` 3D twin of that sample is DELIBERATELY MERGED — the
uniform slot's computed sample is replaced by the override's exact bits while the
slot keeps its uniform angular key + theta. Ring length is unchanged
(replacement, not insertion), so the uniform (N−k) lateral index-pairing stays
valid and the rim is kept out of `inserted_rims` (not routed to azimuth-merge).
This retires the old "coinciding override always = upstream bug ⇒ silent-merge
refused" wall. Fail-closed guards stay loud (`MalformedTopology`): real-scale
coincidence (3D distance ≥ TAU_MODEL), two distinct overrides on one slot, or a
differing-bits collision on the seam / arc endpoint (B-Rep vertices are
authoritative). Applies at both the full-circle rim and arc-chain sites.

**Paper section:** §4.5.5 shared-boundary-point propagation
(`...txt:718-751`) — the single fused overlap-boundary point must appear in this
body's rim sampling for the two meshes to stay identical. Faithful.

**Tolerance decisions (design choice, logged):** angular trigger
`merge_tol = uni_step * 1.0e-6` (`:804`, `:967`) — the pre-existing coincidence
band; identity ceiling = `TAU_MODEL` (`1e-7`), compared as squared 3D distance
`d2 >= tau*tau` (`:1038`/`:1042`, arc `:880`). No new constant; both from the
centralized policy. Same fail-closed rationale as N26.

**Oracles:** `crates/yang-rs/src/tests_unit/boolean_functional.rs` —
`rim_override_ulp_twin_merges_onto_uniform_sample` (`:697`: ring length unchanged,
twin bits present, displaced bits gone, edge NOT in inserted set, closed
2-manifold), `rim_override_bit_exact_uniform_merge_is_byte_identical` (`:741`),
`rim_override_real_scale_uniform_coincidence_stays_loud` (`:767`), plus existing
`rim_override_empty_is_byte_identical` / `rim_override_inserts_into_both_rims_no_t_junction`.
Assay: C0048 (shared driver with N26) still `Unsupported(CoplanarBoolean)` — the
wall keeps moving downstream one honest step at a time. (Superseded: C0048 is
`SupportedCorrect` since the M8 campaign, `assay_kv2.rs:1232`; noted 2026-10-17.)

**Deviation status:** faithful §4.5.5; design decision. No sign-off required.

**Amendment (2026-10-27, roadmap F6 / N89 item 4):** Scope widened from `Curve::Circle`
to `Curve::Ellipse` (both open minor-arc chains `e.start != e.end` and closed full-ellipse
rings `e.start == e.end`) in `crates/yang-rs/src/stage1_tessellate.rs`: on-ellipse
override validation `band = 1e-9 * (1.0 + major_radius)` (`:1190-1217`), minor-arc
override merge (`uni_step` / `merge_tol = uni_step * 1.0e-6` `:1238-1239`, coincidence
test `:1263-1264`, endpoint refusal `:1266-1272`, `TAU_MODEL` real-scale refusal
`d2 >= tau * tau` `:1287-1296`, bit-replace `:1297-1309`), and closed full-ellipse
override merge (`uni_step` / `merge_tol = uni_step * 1.0e-6` `:1360-1361`, coincidence
test `:1370-1371`, seam `k_slot == 0` refusal `:1373-1382`, `TAU_MODEL` real-scale refusal
`:1397-1406`, bit-replace `:1407-1419`). State remains **DELEGATED**; its re-adjudication
home is **roadmap F5** (Stage 1 as §4.1, `docs/yang_faithfulness_roadmap.md` §3 F5).

### N28 — Torus-profile rim crossings: CapLateral torus arm + poloidal opposite-rim projection

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage0/rim_chords.rs` — `enum CapLateral`
(`:370`), `lateral_for_cap` (`:387`; cylinder arm `:424`, torus guard
`rim-lateral-torus-not-2profile` `:451`, torus arm `:459`, `rim-lateral-none`
`:482`), `collect_ring_crossings` (`:563`; torus arms `:578`/`:731`; poloidal
φ = atan2(τ, ρ−R) `:678-679`). Grid alignment in
`crates/yang-rs/src/stage1_tessellate.rs` — `tessellate_torus_face` (`:3204`),
`phi_slot` closure (`:3333`), `tessellate_torus_band` (`:4472`).

**Mechanism:** when a disc cap's rim edge is a torus profile circle
(revolved-circle output) and the coplanar overlap boundary crosses it, the
crossing must be mirrored onto the OPPOSITE profile circle so both rims of the
torus band keep matched sample counts. `lateral_for_cap` was generalized from a
cylinder-only classifier into a `CapLateral` enum with a TORUS arm that detects a
`Surface::Torus` face whose outer loop carries exactly two distinct full-circle
rims of radius ≈ minor. For a crossing on one profile circle it computes the
intrinsic poloidal angle φ = atan2(τ, ρ−R) and mints the opposite point exactly at
the same φ on the opposite circle via `c₁ + r₁(cos φ·u + sin φ·a)` (1:1, no grid
search). `tessellate_torus_face` then aligns its structured θ×φ grid columns by the
rings' actual intrinsic φ values (index-wise on sorted seam-anchored offsets)
instead of assuming uniform slots, keeping the mesh watertight against both seam
discs.

**Paper section:** faithful §4.5.5 (`...txt:718-751`) — overlap boundaries become
shared intersection curves and the boundary sampling must propagate into every
face sharing the subdivided edge.

**Tolerance decisions:** the ring-match uses a fixed band (index-wise on sorted
seam-anchored offsets); the spec explicitly REJECTS a min-gap-derived tolerance
(R0050's Δφ≈9e-16 vs a 4e-16 twin gap would collapse it). The exact `1e-9` literal
for this ring-match band and the `1e-9·(1+R+r)` minor-radius classification band
are documented in the spec but were NOT isolated to a unique source line in this
pass (anchor unverified — flagged in 2026-07-12 catch-up).

**Oracles:** `crates/yang-rs/tests/kv6d_torus_boolean.rs`
(`flush_box_crossing_seam_disc_union` RED→green, `flush_box_contained_in_seam_disc_union`);
unit `crates/yang-rs/src/tests_unit/stage0_rim_projection.rs`. Assay: **R0046**
UNSUPPORTED→CORRECT; **R0025/R0050** advance to typed Stage-4
LocalRefinementRequired (the N2 class); **R0085** was formerly masked by an
UNSUPPORTED(revolve) verdict and now surfaces the pre-existing CDT wall.

**Deviation status:** faithful §4.5.5. No sign-off required.

### N29 — §4.5.3 reversed-point correction via EXACT conic parameters (not the paper's discrete tangent-angle proxy) + near-tangent ellipse relocation

**Amended 2026-12-09 — a curve a removal leaves running out and back loses its point (a READING of `:746-751`, SIGNED by the owner 2026-12-09).** When a removal reduces a closed chain of three points to two, exactly one of them an endpoint of C, the reconnected curve runs out from the endpoint to the other point and back: by the paper's test that point is reversed and its next point is the endpoint, so "we remove p_r". The sweep reads curves as chains of patch-bounding edges and the doubled edge bounds no patch, so the site is read at the removal that makes it (`stage4_correct/reversal.rs`, after the collapse; 2·d_ε gate as elsewhere, a longer move recorded loud). Today's order: corpus `results.json` identical; the rule removes a point in 5 corpus cases and 38 rigid-motion builds of 11 cases, every sweep line of which is identical with the rule off. With F1's order flipped it is the C0058 pin's vertex (`specs/yang_442_classify_after_update.md` §6.1). Pin: `s442_classify_after_update::a_curve_left_running_out_and_back_loses_its_point_on_the_whole_arrangement`. **Signed 2026-12-09.** The reading was put to the owner as: the paper says "If no such next point can be found, we remove p_r and restart the correction from p_b" (`:746-751`), applied where the reconnected curve returns to the point it left; the owner accepted it (owner, 2026-12-09: "yeah, I accept your recommendations", in answer to four questions put in prose with their paper cites).

**Amended 2026-12-09 (second site) — the same reading where a same-point merge reconnects the curve.** §4.3.3's merge of two coincident ends of a curve that has one point between them leaves the same site: C runs out from the merged end to its one point and back, on a doubled edge that bounds no patch. `merge_same_point_classes` reads the chains ahead of each merge (`reversal::out_and_back_after_merge`) and removes the point after it with the helper the sweep's site uses (`reversal::remove_out_and_back_point`, 2·d_ε gate, a longer move recorded loud). The site is read only where the two surfaces cross at the point: §4.5.3's test is against C's tangent `n_A × n_B` (`:736-742`), which a tangent contact does not have — a cylinder touching a plane along a ruling is a lens of two rulings whose far end is no reversal (measured: F0055 and P0026 moved rigidly). Customer: P0038's third boolean, whose `A ∩ B` stopped on a zero-area triangle on today's order and whose union did with F1's order flipped (`specs/yang_442_classify_after_update.md` §6.3). Today's order: corpus `results.json` byte-identical; removes a point in 8 corpus cases and 40 rigid-motion builds of 11 cases, refuses in 13 builds of 4; sweep 1,386 OK / 104 ERR / 6 DIFF, 6 lines changed, all OK → OK with body count, χ and exact volume unchanged (R0016 is now adopted at the second rung: the gate's refusal is recorded where the point was left in a patch). The owner's signature above was given for the removal-made site, worded "applied where the reconnected curve returns to the point it left"; this site is recorded as the same reading and reported to the owner, not signed separately. Pins: `s442_classify_after_update::merging_the_two_ends_of_a_curve_removes_the_point_between_them`, `a_merge_of_a_curves_two_ends_is_read_as_out_and_back`.

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage4_correct/reversal.rs` (extracted 2026-07-13) —
`sweep_reversed_intersections` (`:18`, call `stage4_correct.rs:13059`), param-order test
`d1 * d2 < 0.0` (`:369` in-sweep `site_reversed`, `:1106` in the test-only `conic_param_reversed`),
`conic_param_deltas` (`:1116`), `mixed_cycle_shared_conic`
(`:1178`), `conics_equal_up_to_normal_sign` (`:965`), `is_reversed` (`:1341`),
`reversal_collapse_direction` (DELETED 2026-10-16, Phase 2a-i; now `paper_order_removal` `:407`). Near-tangent ellipse arm:
`project_onto_ellipse_via_cylinder` (call `stage4_correct.rs:11459`, def `stage4_relocate.rs:1362`),
`project_onto_ellipse_nearest` (calls `stage4_correct.rs:11434`, `:11523`, def `stage4_relocate.rs:1443`),
`ellipse_residual` (def `stage4_relocate.rs:1960`, used `stage4_correct.rs:11410`).

**Mechanism:** in a MIXED boundary cycle (solid edges + conic chain), a site `p_r`
whose two incident edges carry the SAME conic (Circle/Ellipse, identity up to
stored-normal sign) is tested for parameter-order reversal — compute the three
points' conic parameters, wrap consecutive deltas `d1 = t_r−t_b`, `d2 = t_n−t_r` to
(−π,π], and flag a backtrack iff `d1·d2 < 0`. The victim collapses onto the
parameter-NEARER bracketing neighbor (not `reversal_collapse_direction`, which
picks the far junction) under a `2·d_ε` gate. A second, deeper arm fixes the
near-tangent ellipse relocation: `project_onto_ellipse_via_cylinder` preserves
cylinder azimuth and amplifies by `1/(n·â)`, silently sliding a corridor vertex
macro-distances; when the azimuth move exceeds the per-site gate it is replaced by
the in-plane nearest point on the ellipse — found by BISECTION of
`f(t)=(a²−b²)cos·sin − |u|a·sin + |v|b·cos` on `[0,π/2]`, NOT Newton (the F0047
divergence) — accepted only if its move ≤ `2·gate/sinθ`.

**Paper section:** DEVIATION FROM LITERAL, faithful to INTENT. §4.5.3 "Correction
of reversed intersection points" (`...txt:679-751`, Fig. 15) prescribes a
discrete tangential-direction analysis (a 45°–135° angle band on sampled
tangents). This implements the same correction via EXACT conic parameters instead
of the discrete-tangent proxy — a strengthening (the exact parameter order can
never mis-diagnose a reversal the angle band would blur). Analogous in spirit to
N24: diverges from the literal method only where the literal method is a
resolution-limited approximation.

**Tolerance decisions (design choice, logged — the "2·d_ε/sinθ corridor budget"):**
the near-tangency relocation corridor budget `2·gate/sinθ` is the acceptance band
for a relocated point's move, first-order from the 1/sinθ distance-to-curve
amplification of a near-tangent surface pair. It appeared at ~5 sites in
`stage4_correct.rs`, extracted 2026-07-12 (F8) into the one helper `tangent_plane_corridor` (`stage4_correct.rs:21`),
called at `:2253`, `:10405`, `:11384`, `:11552` (single-ellipse relocation,
`2·gate/sin_theta`), `:11704` (line metric `2·d_eps/grad`), `:12226` and `:12639`.
The `2·d_ε` collapse gate is at `stage4_correct/reversal.rs:286`/`:291`. These are labeled
in-code as "the torus-block metric — NOT a tolerance widening": the budget is the
provable first-order bound on how far an exact junction can lie from the
inscribed-mesh estimate, not an accept-anything slack. `ellipse_residual` is a
SURFACE metric (a flat move gate over-rejects — the kv11 pin), and nearest-on-
ellipse is bisection, not Newton-from-atan2.

**Oracles:** `crates/yang-rs/src/tests_unit/m5_case_iv.rs`
(`s453d_shared_circle_backtrack_reversed`, `s453d_steep_ellipse_peak_monotone_is_healthy`,
`s453d_conic_identity_up_to_normal_sign`, `s453d_shared_conic_site_eligibility`,
`s453e_near_tangent_ellipse_nearest_projection_bounded`,
`s453_merge_survivor_prefers_exact_vertex`); regression pins in
`crates/yang-rs/tests/n2_rim_mint_adversary.rs`
(`corner_in_band_box`, `corner_in_band_reverts_keep_true_junction`). Assay:
**R0061** RED→GREEN driver, **R0059/R0072** joined CORRECT (class siblings
R0063/R0095/F0085); baseline 238C/0W/53E/4U/0T.

**Amendment 2026-10-16 (cleanup Phase 2a — the victim rule RESOLVED to the
paper's ORDER).** The collapse-VICTIM ranking (`reversal_collapse_direction_ranked`,
spec `yang_453_junction_protected_collapse.md` §3, §3c branch 6, §3d, §3e and
the #145 / pair arms' "nearer neighbour" survivors) and its knob
`YANG_453_RANK` are DELETED. The sweep now walks each intersection curve C
from an endpoint and removes points in the paper's order
(`refs/text/yang2025_hybrid_boolean.txt:746-751`, `paper_order_removal`): at
a reversed `p_r` the next point is removed once a later point of C is known
to resolve the reversal; "if no such next point can be found" — `p_n` is C's
endpoint, or every later point of C stays reversed — `p_r` is removed and
the walk resumes at `p_b`. C's ENDPOINTS (`curve_endpoint`: a curve change,
a run end, a straight-run pair change, an untyped-chain pair change, or a
vertex on ≥ 3 surfaces / a Stage-1 mint) are exact and never removed — that
one definition replaces the five ranking amendments, because the paper's C
"between the two surfaces S_A and S_B" ends where a third surface enters.
Two implementation readings, both stated in the code: (i) the search for
"such next point" is made BEFORE a removal is committed (a literal
remove-then-test strips C of all its good points when `p_r` itself is the
point out of order); (ii) a removed polyline point collapses onto its
NEARER polyline neighbour — the polyline after removal is the paper's either
way, and the shorter collapse is the smaller mesh motion. The DETECTORS
(angle band; exact parameter order on shared conics; progression sign on
untyped pair chains; the R0059 / P0036 overtake arms, which name their own
junction survivor) and the 2·d_ε resolution gate are unchanged — the
detector strengthening stays DELEGATED (B). Kill switches deleted with it:
`YANG_453_PAIR` (incl. its result-changing `census` mode), `YANG_453_SPAIR`,
`YANG_453_OVERTAKE`. Corpus (release, 8 jobs, 900 s): 357C / 0W / 12E / 5EE,
every verdict and detail identical to canonical except R0044, a TIMEOUT
under a loaded host whose re-run alone, after the per-pass rank read was
hoisted out of the per-vertex endpoint test, is SUPPORTED_CORRECT in 515.5 s (canonical HEAD alone the same hour:
510.2 s).
Pins: `tests_unit/m5_case_iv.rs` `s453_*` (the endpoint rule and the order,
incl. `s453_paper_order_removes_p_r_when_no_next_point_resolves`).

**Deviation status:** documented strengthening deviation from the §4.5.3 literal
method; the corridor-budget tolerance is a design decision with the provable
first-order rationale above. No user sign-off outstanding (strengthening
direction; identical to N24's posture).

**Amendment 2026-10-17 (matrix F-3 — the sweep's exits name faces).** The
2·d_ε collapse gate (no paper basis, matrix 4.5.3-13) left a refused
reversal in place SILENTLY; at the sweep's fixed point it now records a T7
`ReversalUnresolved` site naming the faces at p_r and its survivor, so the
§4.5.2 loop refines it and a survivor STOPs at the ceiling. A removal that
drops nothing records T7 before its `Stage4ReversalUnresolved` STOP; the
`max_passes` STOP names the last reversed point instead of `u32::MAX`. The
gate itself stays (DELEGATED with this entry). Corpus: T7 fired on F0064
only (already ERROR); no CORRECT case moved.

**Amendment 2026-11-28 (the paper's detector on every planar conic site).**
The site test no longer follows the loop a site is walked in. A site whose
two edges are ONE planar conic (`geom::curve_plane`; exact curve equality)
or one straight run takes Fig. 15's angle band
(`stage4_correct/reversal.rs:307`, `angle_site_tangent`). Until this date a
conic site took the band only on a patch boundary loop that was all conic,
and exact parameter order on every other loop (the "MIXED boundary cycle"
of the mechanism above); the sweep walks chains now (N81) and has no such
loop. Measured on the corpus: 812 removals by the band (613 on ellipses, 124
on hyperbolas, 66 on circles, 9 on straight runs) for 50 before, and 6,024
over the rotation sweep for 185; every
removal is one parameter order made on the same build
(`results.json` and the 1,870 rotation-sweep lines identical between the two
rules). What is left of the substitute: parameter order on a conic stored
with opposite normals on a site's two edges (no corpus removal) and on
surface-pair curves (1,561 corpus removals, 5,853 over the rotation sweep),
and the progression sign on untyped pair chains (3 and 22). The two pins of the wider band's old failures,
`annular_cap_hole_crossing_stays_loud` and
`corner_in_band_reverts_keep_true_junction`, hold. This narrows the
DELEGATED strengthening; it does not close it.

**Amendment 2026-11-28, later (the direction of the walk).** "For a reversal
point p_r, we remove its next point" (`:746-751`) needs a direction along C,
and the paper states none in so many words. The one direction it names is
the tangent `t_pr = n_A,pr × n_B,pr`, with "if p_b, p_r, and p_n progress
along the intersection curve in sequence, t̃_pr is close to t_pr"
(`:736-742`). **Reading, signed by the owner 2026-11-28 (prose sign-off, A15.7: "approved, continue"):** the sequence along C is the one `t_pr`
points along — `n_A` the normal of A's surface, `n_B` of B's, in that order
(`geom::surface_normal_at`). The 45°–135° band itself is the same from both
ends, so the paper's test does not need the direction; only "next" does.
`stage4_correct/reversal.rs::chain_runs_along_tangent` reads it per chain as
the sign of `Σ (q − p) · (t(p) + t(q)) / 2` over the chain's intersection
edges of one surface pair, and `curve_chains` lists the chain that way; a
ring keeps its first vertex. Until this date an open chain was walked from
its lowest-numbered end, so the points a correction removed followed the
vertex numbering.

Measured against the commit before (corpus, 568 sweep calls): 7,484 chains
were listed along the tangent already and 5,352 are turned round; 625 hold
an intersection edge and have no direction (`n_A × n_B` sums to nothing
along them; 10 cases: C0056, C0117, F0055, F0060, P0020, P0041, P0053,
R0016, R0061, R0081 — not read one by one) and 19,717 are an operand's own
edges, read for the overtake arms — both kinds keep the lowest-numbered end. Of the 54 cases that make a
removal, 42 make the same removals in the same order, 3 in another order, 8
the same number at other points (P0020, P0029, P0034, P0044, P0055, R0032,
R0050, R0070) and R0026 makes 8 for 10. `results.json` is byte-identical;
the rotation sweep holds 1,386 OK / 102 ERR / 8 DIFF with no line changing
status and 7 changing hash, mesh volume or deviation only (P0041 ×4, P0045
×2, R0026); seed 6 holds 189C / 9E / 2T with no document moving. The walk
against the tangent was run on the same binary: the corpus and the sweep
hold the same counts with no line changing status (one detail string,
P0007; 10 sweep lines in hash or mesh volume: P0007 ×5, R0026, R0050 ×4).
So no case decides between the two directions; the tangent's is taken
because it is the paper's and a property of the two surfaces. Still by
index: which chain is read first (`stage4_chains::chains_by`, by patch
set), and the vertex a ring with no endpoint starts at. Pins:
`tests_unit/s453_curve_chains.rs::a_chain_is_walked_the_way_the_tangent_of_its_curve_points`,
`::the_next_point_of_a_reversal_is_the_next_one_along_the_tangent`,
`::a_ring_is_walked_round_the_way_its_tangent_points`,
`::a_chain_with_no_tangent_has_no_direction`.

**Amendment (2026-12-30, what the out-and-back removal leaves).** The
removal's reading is unchanged. What it did not do is the sentence that
follows it in the paper: a curve whose removals leave one point is "a
tangent point or a point on a small loop" (`:540-548`). On
`pm_06_cylinder_cone_cut_s1` the point removed here was the last of a
sliver's curve, and the body went with it. `loop_seed::lone_point_loops`
now reads every curve the §4.3.3 removals — this one among them — reduce to
one point (ledger N91's 2026-12-30 amendment, where the mechanism and its
measurements are).

### N30 — Circle × parallel-plane-line junction closed form (§4.4.1 relocation onto both incident curves)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage4_correct.rs` — `vert_pp_circle_junction`
map (`:1669`), rerouting pass (`:1672-1697`), `dedup_single_pp_line` (call
`:1684`, def `:3676`), relocation loop (`:2586`), `pp_line_circle_junction` call
(`:2588`). `crates/yang-rs/src/stage4_relocate.rs` — `pp_line` (`:930`),
`pp_line_circle_junction` (`:981`). Per-vertex maps `vert_circle` (`:753`),
`vert_pp_planes` (`:816`).

**Mechanism:** a vertex registered in BOTH `vert_circle` (a section circle) and
`vert_pp_planes` (an exact plane∩plane trace line) is a triple point where the
pp-line crosses the circle. A rerouting pass (after the KV11 ellipse×pp pass,
before PR-F3 line×circle) dedups the vertex's pp entries — exactly one distinct
line ⇒ remove from `vert_circle`, insert `(line, circle)` into
`vert_pp_circle_junction`; ≥2 distinct lines ⇒ loud `LocalRefinementRequired`.
The relocation arm solves the pp-line ∩ sphere(C,r) quadratic (chosen over the
transversal plane-piercing form because it is exact for BOTH in-plane and
transversal configs — PR-F3's piercing form is degenerate for the in-plane
class), picks the root nearer the current position that also passes the
circle-plane residual band, retags `t` via `project_onto_circle`, and STOPs loudly
if the displacement exceeds the junction gate. Sibling of the KV11 ellipse×pp
reroute, whose ellipse-only handling previously let the plain `vert_circle`
relocation slide the vertex along the circle off the pp-planes (a Newell-normal
disagreement one op downstream).

**Paper section:** faithful §4.4.1 "Mesh updating" (`...txt:605+`) — a point
terminating two intersection curves must satisfy both; also uses [#1]
Patrikalakis line–quadric closed forms.

**Tolerance decisions:** none new. Reuses the derived junction gate `2·d_ε/sinθ`
(N29 family; sinθ=0 ⇒ INFINITY) and the `OffCurveBeyondChordBand` reject.

**Oracles:** `crates/yang-rs/src/tests_unit/m5_case_iv.rs::s146_pp_line_circle_junction_closed_form`
(`:1272` — in-plane crossing, transversal, line-miss→None, tangent grazing; the
two-distinct-lines over-determined branch STOP asserted at `:1363`). Assay
drivers F0064 (×2 ops, RED→GREEN), R0051, F0067; baseline 241C/0W/50E/4U/0T.
NOTE: R0063 is claimed by both this spec and the N29 spec as a class sibling;
which pass actually resolves it could not be determined from code alone (anchor
unverified — flagged in 2026-07-12 catch-up).

**Deviation status:** faithful §4.4.1 junction relocation. No sign-off required.

### N31 — Cone-ellipse & cone-hyperbola SAME-TYPE junction routing to the triple relocation (KV16 / KV16b)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage4_correct.rs` — `vert_cone_ellipse` map
(`:9044`, built `:9701`), `vert_cone_hyperbola` map (`:9052`, built `:9468`),
`same_type_junction` set (`:9061`), KV16b second-descriptor detection (`:9671`,
diff check `:9677`, `same_type_junction.insert(v)` `:9678`), triple-relocation
trigger `if n_maps < 2 && !same_type_junction.contains(&v)` (DELETED 2026-10-13, f73635d9 — the block now admits by incidence count, `if surfs.len() != 3` `:10338`),
`relocate_onto_implicit_triple` call (`:10345`). `crates/yang-rs/src/stage4_relocate.rs`
— `relocate_onto_implicit_triple` (`:367`), `ConeEllipseReloc` (`:1701`),
`cone_ellipse_residual` (`:1904`), `ConeHyperbolaReloc` (`:1751`).

**Mechanism:** a vertex at the junction of TWO conic sections of ONE cone cut by
two different planes gets both curves' Stage-4 scan arms calling
`vert_cone_ellipse.insert(v, …)` (or `vert_cone_hyperbola`); the second silently
overwrote the first, so `n_maps == 1`, the triple-junction trigger never fired,
and the single-curve relocation moved the vertex onto only the surviving conic —
the other output edge's endpoint was left off its curve and kernel-v2 rejected
("output ellipse-arc endpoint does not lie on its ellipse"). Fix: at the insert
site, detect a SECOND descriptor differing in any of apex / axis_dir / half_angle
/ plane_n / plane_d and add the vertex to `same_type_junction`, which the existing
multi-curve trigger honors — routing 3-surface vertices to
`relocate_onto_implicit_triple` (the exact cone∩planeC∩planeD point) while
≥4-surface vertices keep the loud audits. Field-for-field mirror of the KV16
`vert_cone_hyperbola` arm.

**Paper section:** faithful §4.3.3 / §4.4.1 (`...txt:518-574` / `605+`) — a
junction vertex lies on ALL incident intersection curves and relocation must
respect every constraint.

**Tolerance decisions (design choices, logged):** two constants live in
`relocate_onto_implicit_triple`/its certificate and are the honest homes for two
of the catch-up's flagged tolerance decisions:
- **8εL junction exactness certificate** — `stage4_relocate.rs:121`
  (`junction_certificate_band`, def `:96`): `TAU_WORK.max(8.0 * f64::EPSILON * l)`
  with `l = mag3(p) + refmag`. Doc-comment frames it as "exact to evaluation
  precision," NOT a tolerance widening — the strongest property float arithmetic
  can express (P9-clean).
- **1e-13.max(8εL) Newton work floor** — `stage4_relocate.rs:268` when written:
  `let tau = 1e-13_f64.max(8.0 * f64::EPSILON * l);` [now `:384-387`, per surface since 2026-10-15:
  `TORUS_RELOC_WORK_FLOOR.max(8.0 * f64::EPSILON * l.max(surface_anchor_magnitude(s)))`, the 1e-13 named at `:147`]. The verbatim comment
  (`:258-266`; now `:374-381`) admits the intent honestly: the absolute 1e-13 floor is sub-ULP at
  coordinate magnitude ~4000 (the R0017 corpus scale) and could never converge
  there, so it takes the max with the same 8εL term as the certificate — and
  **"at unit scale 8εL ≈ 5e-15 < 1e-13, so the shipped torus-block behavior is
  byte-identical."** Logged as such: a scale-aware floor chosen to preserve
  existing torus-block byte output while unblocking the large-coordinate class.
  The sibling `relocate_onto_implicit_pair` uses a flat `1e-13` (`:212`, no 8εL
  max). [Stale: the pair (`stage4_relocate.rs:285`) now takes the same anchored 8εL max, `:315-318`.]

Same-type identity is an EXACT field comparison (apex/axis_dir/half_angle/plane_n/
plane_d), never a tolerance.

**Oracles:** `crates/yang-rs/tests/rim_junction_insertion.rs`
(`same_type_ellipse_edge_pierce_endpoints_on_curve` `:1232` — 30° frustum ∖
45°-rotated diamond prism, discriminating check = every output ellipse endpoint on
its own ellipse; sibling `same_type_hyperbola_edge_pierce_endpoints_on_curve`
`:998`). Assay drivers R0004/R0100 (junction FIXED here), R0009/R0091 (attributed
to a separate KV15b micro-scale mint-accuracy residue, not this handler). Commit
0893d5c0 dated 2026-07-11, POSTDATES N24 (2026-07-08) — no prior ledger coverage.

**Deviation status:** faithful §4.3.3/§4.4.1; the two Newton/certificate constants
are logged design decisions with the byte-identical rationale above.

### N32 — Stage-6 output arc orientation obeys the CCW-minor input convention

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage5_topology.rs` — `orient_directed_curve`
(def `:5090`, called at the push sites `:5319`, `:6071` and `:6642`), `emit_topology`
(`:5150`), ambiguity-band posture comment (`:5088-5089`).

**Mechanism:** `emit_topology` created one directed edge copy per face loop but
copied the intersection curve (stored normal included) verbatim from the
undirected mesh-edge map; a clockwise traversal then declared the complementary
(~2π) arc, and Stage-1 sampled nearly a full circle for it (~90 unbalanced edges
⇒ `NonManifoldOutput` when the output re-entered a boolean). `orient_directed_curve`
fixes this: for a periodic Circle/Ellipse copy with start≠end whose CCW sweep
about the stored normal exceeds π, negate that copy's stored normal (the kernel-v2
twin convention: same point set, opposite traversal ⇒ always the minor side); a
sweep < π is copied unchanged; within 1e-6 of π is left ambiguous. Result: a yang
boolean OUTPUT is a valid yang boolean INPUT. The twin-chain bit-identity arm was
implemented then found UNNECESSARY (`ortho_basis(−n) = (e1, −e2)` exactly + atan2
odd symmetry weld the mirrored frames bit-exactly), so kernel-v2 `from_yang_brep`
re-derives the arc sense (<π as stored, >π negated), making the flips transparent.

**Paper section:** §4.4/§4.5 (`...txt:605+`) — intersection curves carry exact
geometry and shared-boundary sampling is the watertightness mechanism. This is an
internal I/O-convention fix (yang output = valid yang input), not a paper method
change.

**Tolerance decisions:** a `1e-6`-of-π arc-minor ambiguity band (`stage5_topology.rs`
near `:5088`/`:5104`); mirrors the kernel-v2 `boolean.rs` directional-normal twin
convention. No geometry is moved.

**Oracles:** `crates/yang-rs/tests/stage6_arc_orientation.rs`
(`output_arc_edges_satisfy_ccw_minor_convention` `:209` RED→GREEN,
`pocket_operand_reenters_plain_boolean` `:293`). No assay case ID — the driver is
yang-DIRECT chained booleans (production re-enters via kernel-v2 which re-derives);
per-case output is byte-identical.

**Deviation status:** internal-convention fix, no paper divergence. No sign-off
required.

### N33 — Disjoint-union passthrough (A ∪ B with A∩B=∅ is the disjoint sum — outside Yang's interacting-solid scope)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/boolean.rs` — `conservative_aabb` (`:1650`),
`union_operands_strictly_disjoint` (`:1697`, re-exported `lib.rs:96`),
`concat_breps` (`:1719`), fast-path dispatch (`:1773-1774`). kernel-v2 arena
merge: `crates/kernel-v2/src/boolean.rs:2945`.

**Mechanism:** a UNION whose operands' conservative AABBs are strictly disjoint is
the disjoint sum — emit the verbatim concatenation of the two input B-Reps
(indices offset, every curve/surface tag preserved) with no pipeline/tessellation
loss. Otherwise every full rim degrades to a `LineSegment` chord polyline and a
downstream boolean dies at the Stage-3 `chord_tol_for_curved_owner` →
`AmbiguousCurve{0,0}` fault. Conservative AABB = vertex hull expanded by
Circle/Ellipse radius, Sphere r, Torus R+r; returns `None` (no fast path) if any
edge carries Hyperbola/Parabola/SurfacePair. Two layers: the yang `boolean()`
passthrough (serves yang-direct chains) and a kernel-v2 arena-level shell merge
(native, preserves faces bit-for-bit — needed because yang's passthrough output is
seam-doubled input-convention topology that `from_yang_brep` will not re-ingest).

**Paper section:** OUT OF PAPER SCOPE. A∪B with A∩B=∅ has no arrangement to build;
Yang 2025 addresses interacting solids. Not a method divergence — a scope
completion.

**Tolerance decision (design choice, logged):** the disjointness band is
`1e-9·(1+scale)` (inside `union_operands_strictly_disjoint`/`conservative_aabb`,
`boolean.rs:1650-1717`). It MUST exceed the YR24 weld band
`2·max(TAU_MODEL, scale·TAU_WORK)` or the near-partial r=1e-8 weld class (yr27) is
stolen from Stage-0. The exact in-body arithmetic literal was confirmed by
function location but not quoted line-for-line in this pass (anchor unverified —
flagged in 2026-07-12 catch-up).

**Oracles:** `crates/yang-rs/tests/disjoint_union_passthrough.rs`
(`disjoint_union_preserves_circle_vocabulary` `:85` RED-first — 4 closed Circle
rims, watertight, volume = sum; `disjoint_union_output_reenters_boolean` `:136`
— the chained Stage-3 `AmbiguousCurve{0,0}` fixture). No new assay case ID;
per-case output byte-identical (baseline 237C/0W/49E/9U/0T at ship).

**Deviation status:** scope completion outside the paper; the disjointness band is
a logged design decision (must dominate the weld band). No user sign-off
outstanding.

**Amendment 2027-01-01 (design review 2027-01-01 D1): the kernel-v2 shell
merge copies its operands.** The arena-level disjoint union built its
result from the operands' own shells — re-parenting them, so the operand
solids no longer owned their faces — and journalled every face as its own
ancestor `(pid, pid, Same)`, the self-edge the ordinary recorder refuses
(`face_lineage` walks it for the length of the journal). It now goes
through `copied_shells_as_boolean_output`, the one routine the
clear-operand set algebra already used: shells are copied into the output
solid, output faces get output pids, and each is journalled against the
operand face it copies. A disjoint union's faces are therefore named the
way an overlapping union's carried faces are. Pin:
`disjoint_body_split::a_disjoint_union_copies_its_operands_and_journals_no_self_edge`
(red without the fix). Scope unchanged: outside the paper.

### N34 — KV6a-tilted: full-turn revolve alternation gate narrowed to consecutive-annuli only

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where (kernel-v2, NOT a yang-pipeline stage):** `crates/kernel-v2/src/construct.rs`
— `build_full_revolve` (`:1680`), consecutive-annuli typed reject (`:1695`,
`NotImplemented("PR-KV6a full-turn revolve with consecutive annular …edges")`),
`start_cap`/`end_cap` now `Option<FaceId>` (fields `:282`/`:286`, capless logic
`:1883-1930`), `REVOLVE_FULL_TURN_TOLERANCE = 1e-9` (`:316`).

**Mechanism:** a full-turn (360°) polygon revolve whose profile has consecutive
wall edges (parallel→cylinder or oblique→cone, no annulus between) died at an
alternation gate demanding strict wall/annulus alternation. The gate is narrowed:
every wall/annulus pairing is now supported EXCEPT two consecutive ANNULI (a
subdivided radial edge). Justification (P8, removes an artificial input
restriction): rim-normal consistency holds for any wall neighbor — adjacent walls
meet head-to-tail so their twin rim half-edges carry opposite ±â normals,
satisfying the curve-twin rule the gate protected. Caps are no longer guaranteed:
`start_cap`/`end_cap` became `Option`; an all-oblique tilted-axis rectangle (4
cone frusta, 0 annuli) builds a capless genus-1 cone-frustum ring with both caps
`None`.

**Paper section:** NONE — kernel-v2 constructor change (surface-of-revolution
vocabulary), not a Yang-pipeline stage. Cites Stroud 2006 §3.1.4 (single-fake-edge
closed curved edges) and P8. Logged here for completeness of the revolve campaign;
strictly this belongs to the kernel-v2 construction layer, not the Yang deviation
surface.

**Tolerance decisions:** none new — reuses `REVOLVE_FULL_TURN_TOLERANCE = 1e-9`.

**Oracles:** `crates/kernel-v2/tests/kv6a_revolve.rs`
(`full_turn_oblique_edge_builds_cone_frustum`, `full_revolve_topology_census_genus_one_washer`,
`full_volume_is_exactly_pi_r2sq_minus_r1sq_h`, `full_mesh_watertight_with_annular_caps`,
`revolve_face_partial_and_full_end_to_end`, `capability_walls_keep_notsupported_marker`).
Assay: **C0070** ERROR→CORRECT (with the meta genus correction euler_target 2→0).
C0070 is not explicitly pinned in `assay_kv2.rs`; the meta/gen_complexity edits
(`tracker(2,4.0)→(0,4.0)`, `C0070.meta.json`) were not re-verified at HEAD in this
pass (anchor unverified — flagged in 2026-07-12 catch-up).

**Deviation status:** kernel-v2 constructor P8 change; no Yang divergence.

### N35 — KV6d: closed-torus & on-axis-sphere full-turn revolve + Stage-4 bounded-face containment guard

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** kernel-v2 constructors — `crates/kernel-v2/src/construct.rs`:
`build_torus_revolve` (`:1978`, full-turn dispatch `:399`), sphere sweep dispatch
(`:2059`, `Surface::Sphere` emission `:2444`), clearance
`REVOLVE_MIN_AXIS_CLEARANCE_REL = 1e-9` (`:311`); `geom::sphere_residual`
(`geom.rs:86`), `validate_sphere_face` (`validate.rs:1640`),
`tessellate_sphere_patch` (kernel-v2 `tessellate.rs:1916` → yang
`stage1_tessellate.rs:4145`). Stage-4 (yang) containment guard —
`crates/yang-rs/src/stage4_correct.rs`, inside `stage4_relocate_and_correct`
(`:723`): wedge gate `2.0*d_eps/sin_theta` (`:2815`), `OffCurveBeyondChordBand`
reject (`:2820`), containment guard block with the C0065 comment (`:2824`+),
per-planar-partner AABB hull loop (`:2838`+).

**Mechanism (two parts):** (1) CONSTRUCTORS — a full-turn revolve of a circle
profile about a strictly off-axis in-plane axis builds a CLOSED ring-torus
(genus 1, minimal-CW aba⁻¹b⁻¹ seam: V=1, E=2 closed circles, F=1 `Surface::Torus`);
a full-turn revolve of a circle centered ON the axis builds a CLOSED sphere
(genus 0, PR-YR12 contract: V=2 poles at center±r·ẑ in WORLD z — the sphere is
isotropic so the seam frame is CANONICAL z-up regardless of the revolve axis,
making `to_yang` a direct emission — E=1 meridian `Curve::Arc` twin, F=1
`Surface::Sphere`). Both re-enter the yang pipeline (Stage-1 doubly-periodic θ×φ
torus grid; sphere lat/long grid or `tessellate_sphere_patch` pole-cap/disk UV-CDT
for boolean-output patches). (2) A Stage-4 BOUNDED-FACE CONTAINMENT GUARD: near
tangency the wedge relocation gate `2·d_ε/sinθ` balloons, letting an inscribed
mesh close an intersection loop early INSIDE the partner's bounded face while the
implicit-pair Newton drags relocated points onto the infinite-surface curve
OUTSIDE that face. The guard rejects (loud STOP) any relocation escaping every
matching planar partner face's vertex-hull AABB (+d_ε), since a correct vertex must
lie on both bounded faces. Planes only — curved hulls under-bound closed seam
loops.

**Paper section:** the constructors are exact/analytic (Stroud 2006 §3.1.4 +
Mäntylä 1988 for the seam CW structure), not a Yang method. The containment guard
lives in the §4.3.3 near-tangency relocation region (`...txt:518-574`) and its
comment explicitly DEFERS the honest near-tangency fix to "the §4.3.3
near-tangency increment" (task #137). That deferral is the real DEVIATION in this
entry: a loud STOP substitutes for the §4.3.3 mesh-topology-matches-exact-topology
handling when the face gap falls under the sagitta.

**Tolerance decisions:** `REVOLVE_MIN_AXIS_CLEARANCE_REL = 1e-9` and
`REVOLVE_FULL_TURN_TOLERANCE = 1e-9` are pre-existing. The Stage-4 wedge gate
`2·d_ε/sin_theta` (`:2815`) and hull inflation `+d_ε` reuse the PR-YR10 chord-band
budget (the N29 corridor family) — no new tolerance-widening constant; the guard's
purpose is to stay LOUD, not to widen acceptance.

**Oracles:** `crates/kernel-v2/tests/kv6d_closed_torus.rs`
(`closed_torus_topology_census`, `closed_torus_mesh_watertight_with_pappus_volume`,
`closed_torus_near_tangent_shaft_stays_loud` — the containment-guard oracle,
`crossing_circle_full_turn_rejected_as_error`, `on_axis_circle_full_turn_builds_sphere`);
`kv6d_sphere_revolve.rs` (`closed_sphere_topology_census`,
`closed_sphere_mesh_watertight_with_ball_volume`,
`closed_sphere_boolean_equatorial_half_cut`, `partial_on_axis_circle_still_rejected`);
yang unit `tests_unit/boolean_functional.rs::torus_closed_full_turn_doubly_periodic`.
Assay: the revolve UNSUPPORTED bucket is now EMPTY (operand construction complete),
but the boolean CASES advance to deeper typed Stage-4 errors — **C0065** pinned
`Category::Error` (`assay_kv2.rs:1193`, near-tangent shaft containment guard);
**C0067** per campaign memory → Stage-4 LocalRefinementRequired (the N2 class),
not explicitly pinned (anchor unverified — flagged in 2026-07-12 catch-up).

**Deviation status:** constructors are faithful/out-of-scope; the containment
guard is an ACKNOWLEDGED deviation — a loud STOP standing in for the §4.3.3
near-tangency mesh-topology handling, remediation tracked as task #137. Not signed
off; actively tracked.

### N36 — Tolerance-vocabulary consolidation (TAU_EVAL) + named surviving divergences

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Date:** 2026-07-12 (design review F8). **Class:** refactor, value-identical —
no behavior change; every replaced literal keeps its exact prior value.

**What changed:**
- The unnamed `1e-9` rounding tier is now the named central
  `cad_primitives::TAU_EVAL` (f64 evaluation/rounding band, scale-relative
  for distances, direct for dimensionless residuals). Renamed-in-place
  consumers: kernel-v2 `YANG_NORMAL_AGREEMENT_TOLERANCE`,
  `validate::NORMAL_AGREEMENT_TOLERANCE`,
  `validate::PLANARITY_BOOLEAN_OUTPUT_TOLERANCE`, `recover::BAND`, four
  inline output-curve acceptance bands in `boolean.rs`, the adapter
  hole-nesting band; yang-rs `brep::MATCH_TOLERANCE`; waffle-types
  `TAU_COINCIDENT`.
- The §4.4.2 corridor formula `2·budget/divergence` (with the
  tangency→INFINITY arm) was duplicated at six sites in
  `stage4_correct.rs`; now one helper,
  `stage4_correct::tangent_plane_corridor` (paper
  refs/text/yang2025_hybrid_boolean.txt:494-537). Future corrections land
  there once.

**Surviving divergences, named honestly rather than unified blind (each a
behavior change requiring a full-assay measurement before touching):**
- `stage4_relocate::TORUS_RELOC_WORK_FLOOR = 1e-13` — 10× tighter than
  `TAU_WORK`; chosen at torus-block ship time for byte-identical behavior.
  Unify-to-TAU_WORK = banked measured debt.
- `stage4_relocate::AMP_TANGENCY_MIN_SIN_CIRCLE_PAIR` (= `MIN_FEATURE_SIZE`,
  1e-6) vs `AMP_TANGENCY_MIN_SIN_CYL_CYL` (= 1e-3): 1000× spread between
  two amplification forms' tangency cutoffs. Both trigger the SAFE fallback
  (`None` → tangent-direction discriminator), so this is conservatism
  spread, not fudge — but it is unjustified; unification = banked measured
  debt.

**Oracles:** value-identical by construction; yang-rs/kernel-v2/waffle-types
suites green post-change. **Sign-off:** refactor, signed off 2026-07-12.

### N37 — Sphere×cylinder and sphere×cone general position → procedural SurfacePair

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Date:** 2026-07-12 (design review F10). **Class:** capability closure —
the two general-position (non-coaxial) sphere degree-4 arms in `ssi-rs`.

**Before:** `sphere_cylinder` NC (`lib.rs:~1063`) and `sphere_cone` NC
(`lib.rs:~1185`) returned `Err(AnalyticalSolutionNotAvailable)` — a staged
gap with pre-M5 "later increment" comments, while the mathematically
equivalent cyl×cyl / cyl×cone / cone×cone arms already returned the M5
procedural `SurfacePair`. So an offset sphere×cylinder boolean loudly failed
where its sibling succeeded.

**After:** both NC arms return `Ok(vec![SsiCurve::SurfacePair { a, b }])` —
structured surface first (cylinder / cone), sphere second, matching the
cyl×cone producer's convention. Same M5 contract (Constitution P8 degree-4
clarification; A15.1 amendment): exact, defined implicitly by the two
surfaces, each concrete point certified by yang-rs Newton projection onto
BOTH.

**CORRECTION (same-day):** the review's premise that "yang-rs / kernel-v2
already carry a `PairSurface::Sphere` operand" was WRONG, so the ssi-rs flip
alone only moved the wall. The end-to-end closure additionally required:
(a) yang-rs `quadric_to_surface` (`stage3_ssi.rs`) — was rejecting `Sphere`
with `UnsupportedSurfaceForSsi`; now maps to `Surface::Sphere`; (b) kernel-v2
`arena::PairSurface` — had NO `Sphere` variant; added `Sphere { center,
radius }`; (c) kernel-v2 `geom::pair_surface_residual_gradient` sphere arm
(`f = |x−c|−r`, unit radial gradient — the simplest quadric, a clean mirror
of the cylinder radial form; unit-tested `sphere_pair_surface_residual_and_gradient`);
(d) `geom::pair_surface_scale` → radius; (e) `boolean::PairSurfaceKey::Sphere`
+ `pair_surface_key` arm; (f) `boolean::yang_surface_to_pair_surface` sphere
arm. The wall message for a non-cyl/cone/sphere pair operand is retained
(only plane/torus reject now).

**Paper basis:** §4.1.2 / §4.3 procedural surface-pair curve. **Deviation:**
none from the paper — this REMOVES a deviation (the staged gap).

**Oracles:** the contract-change tests were updated with the change (they
asserted the staged `ASNA`): ssi2/ssi6/ssi7 NC unit + adversary suites now
assert the canonical `SurfacePair` (cylinder/cone first, both argument
orders → same pair, I4). Full ssi-rs suite green. **Sign-off:** capability
closure, signed off 2026-07-12. Residual: the last `Err` gap in A15.4 is
now closed; `AnalyticalSolutionNotAvailable` remains reachable only as the
documented absolute-band scale-sensitivity fallback (unit tests characterize
it), not as a staged capability gap.

### Batch B — shipped fixes under the P5 solo-operator convention (N38–N47, N55–N56)

### N38 — Stage-3 cone-owning-edge selection tol bound to the EDGE's OWN cone band

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Date:** 2026-07-14 (task #160). **Class:** correctness fix — the Stage-3
SSI curve-selection tolerance for a cone-owning intersection edge was derived
from the WRONG cone band on a multi-band cone solid (a gear/staircase
revolve).

**Code:** `stage3_ssi.rs::cone_chord_tol_for_owner` +
`stage1_tessellate/normals_chord_bounds.rs::cone_band_chord_bound` (new).

**Paper basis:** §4.4.1 / §4.1.2 — the mesh endpoints of an intersection edge
sit on the curved surface's Stage-1 chord approximation, off the exact
analytic intersection curve by up to that surface's Stage-1 chord bound. The
on-curve selection band must therefore equal the Stage-1 chord bound of the
surface the edge lies on (governance A14.3 single source — the SAME bound
Stage 1 guarantees, NOT tolerance widening).

**Before (the bug):** `cone_chord_tol_for_owner` destructured the edge's cone
`Surface` for `apex`/`axis_dir`/`half_angle`, then iterated `owner.faces()`
and returned the FIRST cone face's FIRST rim `cone_chord_bound(height, …)` —
but computed `height = |(that_face's_rim_center − this_edge's_cone_apex)·â|`,
i.e. it paired one band's rim with a DIFFERENT band's apex. On a single-cone
solid the first cone face IS the edge's cone, so this was correct and
unexercised as a bug. On R0003 (a `revolve(gear)` — hundreds of coaxial cone
bands), the edge's ellipse lay on a band at height ≈50 / radius ≈70 whose true
Stage-1 sagitta is ≈0.21 (n_seg=41, max_r=213, global d_ε=0.63), but the
mismatched apex/rim pairing minted `height ≈ 3.3` → a bogus band ≈0.099. The
mesh endpoint, legitimately 0.111 off the exact ellipse (well inside the
band's real 0.21 chord error), fell outside 0.099 → a spurious
`AmbiguousCurve { candidates: 1, matched: 0 }` and a loud `BooleanFailed`.

**After (the fix):** `cone_band_chord_bound(band, faces, edges)` binds the
band to the edge's OWN cone via exact `Surface` equality (the surface is a
same-source copy propagated onto the arrangement edge, so the match is exact),
and returns `cone_chord_bound(max_height_rim, half_angle)` over that band's
own rims (a frustum has two rims; the max-radius rim carries the larger
circumferential sagitta, so it is the band's chord bound). Producer-fault path
(no matching cone rim → loud `AmbiguousCurve { matched: 0 }`) preserved. R0003
now clears BOTH conic selections on its gear bands (the ellipse ⊥ section and
the plane-∥-axis hyperbola section) and advances to a Stage-4
`OffCurveBeyondChordBand` relocation wall (the N2 relocation family) — a
genuine advance, not a conversion (R0003 stays ERROR).

**Why per-band, not the global `d_ε`:** an initial version returned the
owner's global Stage-1 `d_ε` (the `min` over all bands + the rim-AABB, the
value that actually sizes `n_seg`). That is a valid, tighter upper bound —
but it is SMALLER than a given band's own `cone_chord_bound`, and for a
plane-∥-axis HYPERBOLA cut the mesh-endpoint-to-curve distance is amplified
beyond the surface sagitta (a grazing intersection; the cone∩plane conic
membership arms carry no amplification factor, unlike the `line_band` /
`cyl_cyl` arms). Under the tighter global `d_ε` the `frustum ∪ box`
regression test `kv16_hyperbola_boolean` broke (`AmbiguousCurve { 2, 0 }` on
its hyperbola). The per-band bound — the edge band's OWN `cone_chord_bound`,
which is what the single-cone code already returned and thus what that test
was tuned to — is the surgical fix for the mismatch bug without perturbing
that balance, and is byte-identical for every single-cone case. **Named
follow-up:** a principled cone∩plane conic curve-distance amplification factor
(the analog the `cyl_cyl_point_amplification` provides for cylinder pairs) —
the deeper wall behind the grazing-hyperbola residual.

**Oracles:** yang-rs lib units `n38_cone_band_bound_binds_to_matching_band`
(an edge on band A gets band A's bound, not the first-listed band B's),
`…_max_height_rim` (a two-rim frustum uses the h-max rim),
`…_none_without_circle_rims` (producer-fault preserved) — all
mutation-killable. Regression: `kv16_hyperbola_boolean` green (was broken by
the global-`d_ε` variant). Rewrite tier green. **Assay 2026-07-14:
239 CORRECT / 0 WRONG / 51 ERROR / 4 UNSUPPORTED / 1 EXPECTED_ERROR —
identical totals to baseline, 0 SUPPORTED_WRONG, no SUPPORTED_CORRECT lost;
R0003 moves AmbiguousCurve → Stage-4 OffCurveBeyondChordBand, all other cases
byte-stable.** **Sign-off:** solo-operator variant (P5), red/green via the
R0003 probe + mutation-killable units.

### N39 — Cone∩plane conic curve-distance amplification (the N38 follow-up)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**State (2026-12-31): RESOLVED.** (roadmap F4 — an intersection edge is typed after
its points converge; `specs/yang_f4_type_after_convergence.md`.) The
factor's one reader was the Stage-3 `point_tol` closure, deleted with the
band it scaled: an edge of a cone∩plane conic is typed from its converged
points, and on the corpus every such edge's converged points name the
curve the band reading chose (spec §4). `surface_pair_point_amplification` is kept
as a test-only oracle (`tests_unit/m5_case_iv.rs`). The owner's sign-off is
not needed for a reading that is no longer taken; the text below is kept as
the record of it.

**Date:** 2026-07-14 (task #161). **Class:** correctness/faithfulness fix —
the Stage-3 conic membership metric omitted the surface-gradient-angle
amplification, so the flat chord band under-admitted grazing cone∩plane
conics.

**Code:** `stage4_relocate.rs::surface_pair_point_amplification` (new) +
`stage3_ssi.rs::build_intersection_curves` `point_tol` conic arms.

**Paper basis:** §4.4.1 mesh chord → exact curve. A mesh point on a Stage-1
facet chord is off each surface by ρ ≤ its d_ε, but its perpendicular distance
to the intersection CURVE (on BOTH surfaces) is measured in the metric of the
two surfaces' band INTERSECTION: two half-spaces of half-width ρ meeting at
gradient-angle α have an intersection slab of half-width `ρ/sin α`. So the
curve-membership band is `d_ε/sin α`, α = angle between the two surfaces' unit
gradients (`surface_normal_at`) at the point.

**Before:** the `point_tol` closure applied this amplification for `Line`
candidates (`line_band_amplification`, cyl∩plane / cyl∥cyl) and for the
Steinmetz `Ellipse` on a cylinder pair (`cyl_cyl_point_amplification`), but the
CONE∩PLANE conic arms (ellipse ⊥/oblique section, hyperbola for plane ∥ axis,
parabola for plane ∥ generator) fell through to the flat `tol`. For a grazing
plane-∥-axis hyperbola the gradient angle α is small (the plane is nearly
tangent to the cone along the curve; the minimum α for a plane ∥ axis is the
half-angle, so amp up to `1/sin(half_angle)`), so a legitimate mesh chord point
sat up to `1/sin α` further from the exact curve than the raw cone sagitta and
the flat band spuriously rejected it → `AmbiguousCurve`. (N38's per-band bound
absorbed this for the current corpus by being loose; N39 makes it principled —
the band is the geometric curve-distance, not a coincidentally-loose surface
band.)

**After:** `surface_pair_point_amplification(x, surf0, surf1) = 1/‖n̂₀ × n̂₁‖`
— the general `1/sin α` form the `cyl_cyl`/`line_band` factors are special
cases of, evaluated via the shared `surface_normal_at` gradients (so it works
for the cone gradient's ⟂-generator tilt). Wired into the Ellipse / Hyperbola /
Parabola arms for a cone∩plane pair; `None` at the apex singularity or tangency
falls back to the flat band + tangent discriminator (the SAFE direction, never
a silent everything-matches). The on-both-surfaces GATE and the base `tol`
(N38 per-band) are UNCHANGED — the factor only widens conic membership after
the gate, so it can admit a grazing-but-legitimate endpoint, never reclassify a
non-intersection edge.

**Oracles:** yang-rs lib units —
`n39_cone_plane_hyperbola_amplification_is_load_bearing` (a legitimate mesh
point off the yr23 cone within its chord band is REJECTED by the flat band but
ACCEPTED by `flat·amp` — the red/green), `n39_amplification_matches_gradient_cross_product`
(exact `1/‖ĝ₀×ĝ₁‖`; a dot/sin↔cos/wrong-surface mutation fails),
`n39_amplification_none_at_cone_apex` (singularity → None). Integration:
`kv16_hyperbola_boolean`, `yr21_cone_ellipse`, `yr22_cone_parabola`,
`yr23_cone_hyperbola` all green. Rewrite tier green. **Assay 2026-07-14:
239 CORRECT / 0 WRONG / 51 ERROR / 4 UNSUPPORTED / 1 EXPECTED_ERROR —
identical to the N38 baseline, 0 SUPPORTED_WRONG, no SUPPORTED_CORRECT lost,
all ERROR clusters byte-stable.** No corpus case currently DEMANDS the factor
(R0003 already cleared the conic selection under N38 and now blocks at Stage-4);
this is a faithfulness increment that makes the conic band principled and
robust for grazing cuts (governance §0.1 — a faithful stage lighting zero new
cases ships). **Sign-off:** solo-operator variant (P5), red/green via the
load-bearing unit test + mutation-killable primitive units.

### N40 — Backtrack-spike normalization of chained-boolean-drift operand loops

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/brep.rs` —
`BRep::normalized_without_backtrack_spikes` + free helpers
`is_backtrack_spike_pair` / `clean_spike_loop`; wired at the top of
`crates/yang-rs/src/boolean.rs::boolean` (after the Case-IV phantom-guard
rebind, before Stage 0).

**Mechanism:** a chained boolean OUTPUT can carry an invalid, self-overlapping
boundary loop: a straight edge `a→v` overshoots a near-tangent arc/line junction
`b` by a tiny real-scale amount, then a second straight edge `v→b` backtracks to
`b` (F0064 face 590: `v1189 → v1190`(x=−0.15811, overshoot) `→ v1191`(x=−0.15936,
the `Curve::Circle` arc start); the spurious needle `v1190` is degree-2 and
purely collinear, ~1.3e-3 from `v1191`). Re-tessellating this loop emits a
zero-area triangle `[1189,1190,1191]` that survives the Cherchi arrangement and
trips the Stage-4 watertight gate (`check_watertight_2manifold`,
`s4-halfedge-pairing`). The normalization merges, per face loop, any consecutive
`LineSegment` pair `(a→v, v→b)` whose `a,v,b` are collinear (`|d1×d2| ≤
1e-9·|d1||d2|`) AND reverse direction (`dot(v−a, b−v) < 0`) into a single
`LineSegment` `a→b`. Two safeguards make it correct:
- **Arc-safe:** the merge requires BOTH edges to be `LineSegment`, so a genuine
  arc/line junction (one edge is `Curve::Circle`) is never merged.
- **Conformance under a zigzag:** a shared straight edge can carry BOTH the
  spurious spike and the real arc junction as near-coincident collinear
  backtracks (F0064's wall walks `…→1191→1190→1189`, so both `1191` and `1190`
  are backtracks). A global `protected` set (endpoints of any non-`LineSegment`
  edge) forbids removing `1191`, so every face that shares the edge converges on
  removing the SAME spurious vertex `1190` — the top face and its wall stay
  boundary-conformal.

**Paper basis / deviation status:** NOT a Yang deviation — the paper assumes
valid manifold operands (§4.1). This is an INPUT-robustness normalization that
repairs an invalid self-overlapping loop produced by a prior boolean's arc/line
near-tangency (the deeper producer defect is task #137 territory). The true
`b→a` reverse of a merged edge is preserved on the neighbouring face by the same
per-loop rule, so no B-Rep contract is weakened.

**P9/S7 safety:** a collinear *backtrack* is a self-overlap that NEVER occurs in
a valid simple polygon, so the merge can only fire on already-invalid input and
cannot alter any currently-passing tessellation (the same structural-safety
argument as the S7 certainly-fatal chord split). Normal collinear Steiner points
(`dot ≥ 0`, `v` strictly between `a` and `b`) are preserved for conformance.
The fast path (`normalized_without_backtrack_spikes` returns `None`, no clone,
no re-tessellation) covers the overwhelming majority of booleans.

**Tolerance decisions:** one — relative collinearity `|d1×d2| ≤ 1e-9·|d1||d2|`
(⇔ `sinθ ≤ 1e-9`, far below any real corner; a reflex/convex vertex has
`sinθ = O(1)`). No absolute-distance band: the backtrack (`dot < 0`) is the
load-bearing discriminant, and it is scale-free.

**Oracles:** yang-rs lib units in `brep.rs::spike_normalization_tests`
(`detects_backtrack_spike_pair`, `protected_arc_junction_is_not_removed`,
`collinear_steiner_point_is_not_a_spike`, `reflex_corner_is_not_a_spike`,
`clean_loop_merges_spike_and_preserves_arc_junction`, `clean_brep_returns_none`).
Integration: F0064 (task #146) — the `s4-halfedge-pairing` wall is RETIRED (the
spike triangle is gone and the top/wall boundaries are conformal); the case then
advances to a SEPARATE, pre-existing `s4-shell-euler chi=3` layer (the same
odd-χ shell class R0051 already sits in), so F0064 stays ERROR pending that
second increment. **Assay 2026-07-14: 239 CORRECT / 0 WRONG / 51 ERROR /
4 UNSUPPORTED / 1 EXPECTED_ERROR — byte-identical to the N39 baseline (exact
same 51-case ERROR set), 0 SUPPORTED_WRONG, no SUPPORTED_CORRECT lost.** A
faithful robustness increment that retires one defect layer (the spike
`s4-halfedge-pairing` wall) and lights zero new cases (governance §0.1 — a
principled, tested, zero-regression fix ships).

**Sign-off:** solo-operator variant (P5), red/green via the mutation-killable
primitive units. Deviation entry per P2 Yang-increment clarification.

### N41 — Doubled-membrane removal at the Stage-4 shell gate (the χ=3 sub-layer of the #146 non-2-manifold class)

**State:** **RESOLVED 2026-11-06: the cancellation is RETIRED** (amendment at the end of this entry). Before that: DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage4_relocate.rs` — `remove_doubled_membranes`
(+ `membrane_orientation_sign`); wired at `crates/yang-rs/src/stage4_correct.rs`
step (4a1), immediately before the pinch-vertex split (4a2) and the
`check_watertight_2manifold` shell gate (4b).

**Mechanism:** the mesh boolean can mint a DOUBLED MEMBRANE — a pair of
triangles with the IDENTICAL vertex set and OPPOSITE winding — when a
backtrack-spike / near-tangent junction leaves a spur vertex just off a real
edge. The two coincident, opposite-normal triangles form a zero-thickness "fin"
that contributes NOTHING to the represented point-set, yet each of its three
shared edges gains one surplus `fwd` + one surplus `rev` directed half-edge. The
`fwd == rev` watertight pairing still holds (so the halfedge gate passes), but
the shell's Euler characteristic reads the topologically IMPOSSIBLE odd value
`χ = 3` (exactly one double-cover edge: `3f − 2e = 2`), and the per-shell Euler
gate in `check_watertight_2manifold` stops loud with `NonManifoldOutput`.
Measured drivers (probe `DOUBLECOVER_EDGE_PROBE`): **R0051** op-3, shell
`v=133 e=392 f=262 χ=3`, membrane `{116,117,132}` on edge `(116,132)` (apex
`117` area 2.4e-9, used by NOTHING but the two fin copies); **F0064** op-4, shell
`v=1300 e=3893 f=2596 χ=3`, membrane `{1237,1282,1290}` (apex `1290`, likewise
tri-incidence 2). The pass groups triangles by ascending-sorted vertex triple,
cancels each opposite-winding pair (removing BOTH copies), and leaves the spur
apex dangling for the caller's `compact_unreferenced_verts`.

**Why removal is correct (three independent properties):**
- **Volume / point-set preserving** — a doubled membrane is a zero-volume fin;
  the two copies carry opposite normals and cancel exactly.
- **Edge-balance preserving** — removing both copies drops `fwd` AND `rev` by one
  on each of the three shared edges, so the `fwd == rev` invariant is maintained
  and an edge that reaches zero simply vanishes. The pass can NEVER open a new
  boundary or unbalance an edge, which is why it is safe without re-examining the
  surrounding star (contrast the pinch-VERTEX split, which needs the closed-fan
  guard). Each membrane raises `χ` by exactly 1, so removing it lowers `χ` by 1
  toward the honest even value — and removal is done regardless of parity, so a
  TWO-membrane shell (which would read an even `χ` and SILENTLY masquerade as a
  higher genus — the same P9 silent-wrong hazard the pinch-split spec flagged)
  is also healed.
- **No-op on any valid 2-manifold** — a valid closed oriented mesh never
  contains two triangles sharing a vertex set, so the pass is BYTE-IDENTICAL on
  the entire green corpus (I5, the fast path returns `removed == 0` with the
  triangle array untouched).

**Paper basis / deviation status:** NOT a Yang deviation — the paper assumes the
mesh boolean emits a clean manifold (§4.4). This is the mesh-level dual of the
already-shipped tangency pinch-VERTEX split (spec `yang_tangency_pinch_split.md`,
task #86): the standard manifold B-Rep representation of a self-touching /
degenerate-fin output is per-sheet topological cleanup (Mäntylä [#23]). A
same-winding coincident pair (a DIFFERENT defect, not a cancelling fin) is
deliberately left for the loud gate (P9 — do not mask an unexplained defect).

**P9/P10 safety:** purely combinatorial — NO positional tolerance. The
discriminant is exact vertex-set identity + opposite winding parity, both
tolerance-free, exactly like `split_pinch_vertices`. Because the pass is a strict
no-op on clean meshes it cannot alter any currently-passing output.

**Tolerance decisions:** none.

**Oracles:** yang-rs lib units in `tests_unit/membrane.rs`
(`doubled_membrane_heals_odd_chi_shell` — the χ=3 tetra-plus-fin fixture heals to
χ=2; `clean_shell_is_byte_identical` — I5; `same_winding_duplicate_is_left_for_the_gate`
— the P9 guard / winding-sign mutation catcher; `membrane_orientation_sign_is_parity`).
Integration: F0064 and R0051 — the `s4-shell-euler χ=3` wall is RETIRED for both
(each shell heals to a valid χ). Both remain ERROR because they are MULTI-LAYER
cases (like F0059 was): F0064 advances to a pre-existing Stage-6
`s6-planar-positive-count face 9` wall, R0051 to a pre-existing kernel-v2
Newell-normal re-entry wall — separate, deeper defects this fix EXPOSES rather
than introduces (the standard "peel a layer" progression of the #146 class).
**Assay 2026-07-14: 239 CORRECT / 0 WRONG / 51 ERROR / 4 UNSUPPORTED /
1 EXPECTED_ERROR — every one of the 295 cases keeps its EXACT baseline category
(a full per-case diff against the pre-fix run is identical), 0 SUPPORTED_WRONG,
no SUPPORTED_CORRECT lost. A faithful robustness increment that retires the χ=3
doubled-membrane wall for both drivers (each shell now heals to a valid χ before
advancing to its deeper pre-existing layer) and lights zero new cases
(governance §0.1 — a principled, tested, zero-regression fix ships).**

**Sign-off:** solo-operator variant (P5), red/green via the mutation-killable
`membrane.rs` units. Deviation entry per P2 Yang-increment clarification.

**Amendment (2026-11-06): the cancellation is RETIRED** (roadmap F2, "retire the
repairs it subsumes, cheapest proof first").
- **Why it was a substitute.** §4.4.3 makes the updated mesh watertight and
  2-manifold by construction, and §4.5 handles what is not. A cancelled fin is a
  post-hoc repair of a §4.4.1 update defect, and it said nothing about where the
  defect came from.
- **Why nothing needs it now.** The fins were the update CDT's chord landing on a
  triangle the other operand already held: the triangle form of N106's one root.
  N106 increment 2's separation inserts a Fig. 11(c) surface point there (`:564-566`).
  A print-only census (`YANG_REPAIR_CENSUS=<file>`, `repair_census.rs`) counted
  the pass's removals:
  - main: **0** on the canonical corpus (360C / 0W / 9E / 5EE / 0T) and **0**
    on prospector seed 6 (187C / 0W / 10E / 3T at a 900 s budget);
  - with the I2d refusal off (`census-trial` = `n106-inc2-trial` + census):
    **0** on the corpus (360C / 0W / 9E). Before the separation, the same
    refusal-off corpus had N41 cancelling membranes in seven cases.
- **What replaces it.** The shell gate checks N41's own discriminant (same vertex
  set, opposite winding, no tolerance) via `stage4_relocate::doubled_membranes`,
  and fails loud as `s4-doubled-membrane`. `boolean::failures::membrane_sites` makes
  it a §4.5 T4 site naming the fin's faces. This also closes the silent hazard
  this entry recorded. A fin on three existing edges adds two faces and no edge,
  so on a genus-1 shell it reads χ = 2 with every half-edge paired. The old gate
  passed that.
- **Pins** (`tests_unit/membrane.rs`):
  - `a_membrane_that_evens_chi_still_stops_the_gate` (3×3 grid torus plus fin).
    It fails with the gate's membrane check removed: mutation run, the other
    10 units still pass.
  - `the_gate_names_a_doubled_membrane`.
  - The original removal units stay. `remove_doubled_membranes*` is now
    `#[cfg(test)]`, kept for them and for the I3 side-label pins in
    `s442_side_labels.rs`, the way `split_tri_at_edge` was kept.
- **Scope on the full arrangement (I3):** with patch labels, the check counts
  a membrane only inside one `TriangleSideLabel` patch, as the scoped
  cancellation did. Two opposite sheets of different patches are operand
  boundaries awaiting §4.4.2 classification. Pinned by the existing
  `s442_side_labels.rs::per_operand_manifold_gate_distinguishes_cross_patch_interior_chord_from_fold`,
  which caught the unscoped first version. Production passes no labels.
- **Not touched:** `collapse_vertex`'s own opposite-winding pleat cancellation
  is a separate site, still open under N89 / F2.

### N42 — Stage-6 planar-face GROSS-non-planarity self-check (producer-contract enforcement for the #146 off-plane emission class)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage5_topology.rs` — `emit_topology`, planar
branch, immediately after the `positive_count` (E3) check and before loop
emission. Guard tag `s6-planar-loop-nonplanar` (self-localizing via
`NONMANIFOLD_SITE_PROBE`).

**Mechanism / gap closed:** yang's Stage-6 planar-face assembler validated only
the winding *sign* of each loop (the Newell area's sign along the inherited
normal, via `positive_count`), never that the loop is actually **planar** (all
loop vertices ON the inherited plane). So a planar output face carrying a
GROSSLY off-plane loop vertex — the task-#146 class (F0064 / R0051) — was emitted
as a *non-planar "planar" face*: structurally invalid output that only a
DOWNSTREAM consumer's gate caught, far from its source (kernel-v2 `from_yang`'s
Newell-agreement wall `InvalidBooleanOutput("plane normal disagrees with its
outer-loop Newell normal")` on the *next* chained op for R0051; or the F1
production planarity gate `validate_boolean_output_planarity`). This violates
yang **HARD RULE #4** ("output must be 2-manifold/valid or yang-rs returns
`Err`"): the producer was shipping a contract violation for a consumer to detect.
The gate makes every planar output face check `|n·p + d| ≤ TAU_MODEL·(1+max|coord|)`
for every loop vertex and rejects with a loud `NonManifoldOutput` naming the face,
off-plane vertex, and residual.

**Band = `TAU_MODEL` (1e-7), NOT `TAU_EVAL` — the load-bearing tolerance
decision (P9).** A boolean output planar face is only planar to the MODEL
coplanarity tolerance, because Stage-0 near-coplanar preprocessing legitimately
merges faces whose seam vertices carry a residual up to `TAU_MODEL`. The DESIGNED
proof of this is `yr27_face_resolution::near_partial_overlap_residual_1e8`: a
1e-8-residual near-coplanar union whose output is asserted VALID (watertight,
χ=2, volume that *includes* the residual). A `TAU_EVAL` (1e-9) band here would
false-positive on that designed near-coplanar class (it rejected the 1e-8 fixture
in the first cut of this gate — the P10 correction that produced this band). So
this is deliberately the **GROSS**-defect producer wall: a real topology bug (a
cylinder wall sliver grouped into a floor patch, an over-determined junction
relocated onto the wrong surface subset) is ≥ `MIN_FEATURE_SIZE`-scale (1e-6),
≥10× `TAU_MODEL`, while every legitimate near-coplanar residual is ≤ `TAU_MODEL`.
kernel-v2's F1 gate (`TAU_EVAL`) remains the stricter FINAL adjudicator of
sub-`TAU_MODEL` slips (e.g. F0069's 3e-8, still F1-caught, unchanged). This is a
`REJECT`, never a snap — a > `TAU_MODEL` off-plane vertex is a real defect.

**Zero corpus-regression (assay path):** every corpus case flows through
kernel-v2's `boolean_op`, whose F1 gate (`TAU_EVAL`, STRICTER than this
`TAU_MODEL`) already rejects any planar face with an off-plane loop vertex. Any
face this yang gate would reject was therefore *already* rejected downstream → the
case was already `ERROR`, never `CORRECT`; the gate cannot demote a corpus
`CORRECT` case. Confirmed empirically: full assay **239 CORRECT / 0 WRONG /
51 ERROR / 4 UNSUPPORTED / 1 EXPECTED_ERROR — byte-identical categories to the
pre-fix baseline.** What changes is *attribution*, not category: R0051 (`face 3
vert 131 off-plane d=-1.187e-3`) now fails at the yang producer instead of a
confusing cross-op consumer wall; F0064 (`face 4 vert 1277 off-plane
d=-8.331e-2`) now reports the TRUE root cause (a real-scale off-plane vertex)
instead of its former downstream *symptom* wall `s6-planar-positive-count`.
F0069 (3e-8, sub-`TAU_MODEL`) is unaffected — still adjudicated by F1.

**One yang-LEVEL unit test exposed a masked defect (NOT a corpus regression, P9).**
The rewrite tier flagged exactly one previously-green test,
`stage6_arc_orientation::pocket_operand_reenters_plain_boolean` (#133). It calls
yang's `boolean()` DIRECTLY (not via kernel-v2 `boolean_op`), so F1 never guarded
it — it asserted only mesh *watertightness*. Its `pocket − tool` output has a z=1
"floor" planar face swallowing a cylinder wall-SLIVER triangle (all three verts
on the r=2 pocket wall at z ∈ {0,1,2} — the face is 1.0 off its own plane, ≫
`TAU_MODEL`). The mesh is watertight, but the B-Rep is invalid; the same output
already failed `from_yang`'s Newell gate downstream, so this case NEVER produced a
valid kernel solid — the watertightness oracle was masking the malformed floor
face. The gate correctly walls it; the test is quarantined `#[ignore]` (task
#162) with the restoration path (fix the Stage-5 wall/floor TessellationMap
attribution so the floor patch stops swallowing the wall sliver). A NEW,
precisely-localized follow-up defect, recorded — not masked. (A second yang-level
test, `near_partial_overlap_residual_1e8`, was momentarily red under the first
`TAU_EVAL` cut and is GREEN under the final `TAU_MODEL` band — it is the design
fixture that pinned the band.)

**Not a fix for the underlying mint defects (P9/P10):** this gate makes the
class fail HONESTLY at its source with a diagnostic; it does NOT relocate or snap
the off-plane vertex (band-widening / silent repair is forbidden — spec
`f0069_offplane_gear_rim_emission.md` "What NOT to do"). The two distinct
mint-site defects it now localizes remain open epics, planned but not landed:
- **R0051 — over-determined thin-slab junction.** Root-caused this session
  (probe `KV11_PROBE` + per-vertex surface-residual dump): output vertex 131 is
  the transversal piercing of the `cyl12 ∩ cyl13` degree-4 SSI curve through a
  thin slab bounded by two PARALLEL, opposite-normal planes (faces 11 & 15,
  1.187e-3 apart at model scale 3.37e-3). Exact topology needs TWO distinct
  piercing vertices (`cyl∩cyl∩plane11` and `cyl∩cyl∩plane15`); the mesh boolean
  merged them into one vertex, exact on {cyl12, cyl13, plane15} and 1.187e-3 off
  plane 11. Faithful fix = Stage-4 vertex SPLIT (per-plane copies reconnected by
  the `cyl∩cyl` edge). This is the "mesh topology ≠ exact topology" family (task
  #137).
- **F0069/F0072 — chained seam-crossing tangential slip** (~6e-8), a
  seam-crossing point inserted on a vertical tooth-flank edge off the flank plane
  by a prior op's coplanar/overlay processing (spec
  `f0069_offplane_gear_rim_emission.md`). Faithful fix = mint the seam-crossing
  point by exact intersection with the flank plane at its Stage-0/6 insertion
  site.

**Tolerance decisions:** the band is `cad_primitives::TAU_MODEL` (1e-7, the model
coplanarity tolerance) — see the load-bearing rationale above. No new constant
introduced; no existing band widened (F1 stays `TAU_EVAL`).

**Oracles:** yang-rs lib unit `tests_unit::topology::s6_planar_loop_offplane_vertex_rejected`
— the mutation-killable pair (an off-plane quad rejects `NonManifoldOutput`; the
same quad flattened onto its plane assembles to exactly one face). Integration:
full assay category-stable (above); R0051 (1.187e-3) and F0064 (8.331e-2)
confirmed re-attributed to the `s6-planar-loop-nonplanar` producer wall; rewrite
tier GREEN with `near_partial_overlap_residual_1e8` (the band's design fixture)
passing and `pocket_operand_reenters_plain_boolean` quarantined (task #162).

**Sign-off:** solo-operator variant (P5), red/green via the mutation-killable
`topology.rs` unit. Deviation entry per P2 Yang-increment clarification.

### N43 — Stage-6 geometric attribution measures a `Plane` face by its triangle's WORST vertex, not the centroid (the #162 wall-sliver mint fix, root of an #146 driver)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/boolean.rs` — the Stage-6 geometric
face-attribution fallback (`plane_dist` closure inside the per-kept-triangle
resolution loop), the LINEAGE-LESS path taken when the input B-Rep carries no
provenance map (a yang boolean OUTPUT chained directly back into another
boolean, or a `from_mesh` B-Rep — `ProvMiss::NoLineage`).

**Mechanism / gap closed:** the geometric fallback attributes each kept mesh
triangle to the input B-Rep face it lies on by measuring the triangle's
**centroid** distance to each candidate surface and keeping the nearest (an
"exact" hit within `TAU_WORK` dominates a curved "band" hit). For a `Plane`
face this centroid-only test is FOOLED by a triangle that STRADDLES the plane
symmetrically: a tall cylinder-wall triangle whose three vertices sit on the
r=2 wall at z ∈ {0, 1, 2} has its centroid at z=1 — EXACTLY on the z=1
pocket-floor plane (distance 0, an exact hit) — while NO vertex is on that
plane. So the wall sliver was attributed to the horizontal floor face, and
Stage-6 flood-fill grouped it into the floor patch, emitting a "planar" floor
face carrying a loop vertex 1.0 off its own plane (a HARD RULE #4 violation
that N42's producer self-check then correctly walled as
`s6-planar-loop-nonplanar`). The YR27 `point_strictly_in_planar_face`
containment tie-break could NOT fix this: the pocket floor's loop has ARC edges
(where the slot meets the cylinder wall), so the planar 2D test returns `None`
(undecidable — a curved loop edge's chord would misrepresent the boundary) and
never excludes the false hit. And the tie-break only runs on MULTI-hit ties,
whereas the straddle is a UNIQUE exact hit.

**The fix:** a triangle lies IN a plane iff ALL THREE of its vertices do.
For a `Plane` face (that is NOT a Stage-0 canonical pair plane), membership is
now the MAXIMUM of the three vertices' plane-distance magnitudes, not the
centroid's. The straddling wall triangle then measures its true membership
distance (1.0 off the floor) and is rejected; it falls through to the
cylinder-wall band hit and is attributed to the cylinder — the correct owner.

**Byte-stability (P9, load-bearing):** for a GENUINE on-plane triangle every
vertex is exactly on the face plane, so `max == centroid == 0` — the exact
tier, membership, and tiering are byte-identical to the centroid rule. The only
behavioral change is REMOVING a false straddle hit (centroid coincidentally on
a plane the triangle is not in). The all-planar box fuzz (900 cases) and every
clean planar hit are therefore unaffected. **Two classes deliberately keep the
centroid basis:** (a) Stage-0 canonical **pair-plane** faces — their loop
vertices carry a DESIGNED band-level off-plane residual from the coplanar weld
(`stage0_pair_plane` branch, measured against the pair's canonical plane at its
`band`), so per-vertex max would mis-tier a legitimate near-coplanar weld; and
(b) **curved** faces (Cylinder/Sphere/Cone/Torus) — a wall/cap triangle sits
`d_ε` INSIDE the analytic surface BY CONSTRUCTION, and the centroid is the
`signed_distance_to_surface` basis the per-face `d_ε` band was tuned against
(per-vertex distance would mis-tier it). This is the root-cause mint fix the
#162 quarantine named ("fix the Stage-5 wall/floor attribution"), located
precisely at the geometric fallback that does that attribution for a
lineage-less chained input.

**Tolerance decisions:** none — no constant introduced or widened. Membership
still uses each face's own A14.3 `tol_for` band; only the DISTANCE BASIS for a
non-pair `Plane` face changes from centroid to worst-vertex (both exact f64
plane evaluations).

**Oracles:** `stage6_arc_orientation::pocket_operand_reenters_plain_boolean`
un-quarantined (task #162 closed) — now asserts `assert_watertight` AND
`assert_planar_faces_are_planar` (every output `Surface::Plane` face's loop
vertices lie on its stored plane within `TAU_MODEL`, the B-Rep twin of N42's
producer check). Mutation-killable: reverting the `plane_dist` change
re-attributes the wall sliver to the floor and the boolean fails at N42's
`s6-planar-loop-nonplanar` gate. Regression: full assay category-stable (see
below); rewrite tier GREEN.

**Sign-off:** solo-operator variant (P5), red/green via the un-quarantined e2e
oracle (red at N42's gate before the fix, green after). Deviation entry per P2
Yang-increment clarification.

### N44 — Mixed-orientation side-A faces in an n-ary coplanar plane group (M8 slice h, task #147)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Where:** `crates/yang-rs/src/stage0/nary.rs` — `overlay_nary_group`: the
`nary-mixed-orientation` side-A wall (removed) and the per-A-face override
winding in the `tris_for([AOnly, Overlap], poly_a, …)` emission.

**Paper basis:** [#24 Yang et al. 2025 §4.5.5, Fig. 16] — the A-only /
B-only / overlap segmentation is a partition **of the plane**, independent of
per-face orientation; orientation enters only when lifting each region back to
an oriented output face.

**Mechanism / gap closed:** a plane group whose side-A faces have MIXED
orientation vs the group frame `n̂` — some outward-`+n̂`, some outward-`−n̂` —
was walled as `CoplanarFacesUnsupported`. It is a VALID non-convex solid, not
a defect: on a 2-manifold, opposite-normal coplanar faces must occupy
2D-DISJOINT regions of the plane (overlapping ones would be a zero-thickness
membrane a manifold boundary cannot expose). Verified for the driver R0015:
the `+n̂` faces `{0,1}` have ZERO 2D self-overlap with the `−n̂` faces `{7,8}`,
while the side-B disc `B0` positively overlaps all four (it spans both
orientations' disjoint sub-regions). The exact overlay
(`coplanar_overlay_multi`) classifies coverage WINDING-INDEPENDENTLY (module
contract: "outer/hole winding direction is irrelevant"), so its region
partition and per-triangle `poly_a` source-face attribution are already
correct for both orientations. The ONLY orientation-dependent step is the
per-A-face override winding: an overlay triangle is CCW in the frame ⇒ normal
`+n̂`, so a `−n̂` face must SWAP its emitted triangles — exactly as an opposing
side-B face already does.

**The fix:** replace the hard-coded `swap = false` for every side-A face with
per-face `face_swap_a(fa) = face_dot(a, fa) < 0.0`. Side B is unchanged (still
requires uniform orientation; a mixed-orientation B stays walled — out of
scope).

**Byte-stability (P9, load-bearing):** a uniform `+n̂` group (EVERY currently
supported group) has `face_dot > 0` for all A faces ⇒ `face_swap_a == false`
everywhere ⇒ the emission is byte-identical to the historical path, and the
removed wall never fired for such a group. The behavioral change is confined to
`−n̂` faces, which appear ONLY in a mixed-orientation group. Verified: all 290
yang-rs lib tests green (incl. every slice-f/g Stage-0 test); and the FULL
295-case corpus (release `full_corpus_categorized`, ASSAY_JOBS=8, the four
budget-TIMEOUTs R0019/F0072/F0085/F0090 resolved serially — ERROR/ERROR/ERROR/
CORRECT) is **byte-stable except R0015**: `239 CORRECT / 0 WRONG / 52 ERROR /
3 UNSUPPORTED / 1 EXPECTED_ERROR`, i.e. the pre-N44 baseline
(239C/0W/51E/4U/1EE) with the SINGLE net change being R0015 UNSUPPORTED→ERROR
(CORRECT unchanged, WRONG still 0). Driver R0015
`UNSUPPORTED(coplanar-boolean)` → `ERROR` — it advances PAST this Stage-0 wall
(reaching Stage-2 mesh boolean, which requires watertight manifold input, then
Stage-4) to a PRE-EXISTING deeper gap `Stage-4 OffCurveBeyondChordBand` (the
N2/LRR SSI-relocation family, same typed class as R0003). Retiring a Stage-0
coplanar wall and exposing the pre-existing deeper layer is the established
increment pattern (cf. N40/N42); R0015 leaves the coplanar-UNSUPPORTED bucket
(3→2: R0007, R0071 remain) and joins the general curved-boolean N2 epic.

**Tolerance decisions:** none — no constant introduced or widened. `face_dot`
is an existing exact f64 plane-normal dot product; the change is purely which
per-face boolean drives an existing winding swap.

**Oracles:** `nary_mixed_orientation_group_stage0_watertight` (stage0/nary.rs)
— an offset flush-stack A with a `+z` and a `−z` face coplanar at `z=1`
(2D-disjoint) unioned with a B box flush at `z=1` spanning both; asserts
Stage-0 no longer walls, `mesh_a` is watertight (edge-balanced), and every
`−z`-face triangle winds `−n̂`. Mutation-killable: reverting `face_swap_a` to
`false` tears `mesh_a` (watertight assert fires) and flips the `−z` normals.

**Sign-off:** solo-operator variant (P5), red/green via the new unit oracle
(red — shell tears — under the reverted-swap mutation, green after). Deviation
entry per P2 Yang-increment clarification.

### N45 — Stage-3 SSI position tie-break for CROSSING cone-apex generator lines (R0008, task #163)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Amendment (2026-12-31, roadmap F4 — an intersection edge is typed after
its points converge; `specs/yang_f4_type_after_convergence.md`).** The Stage-3
block is deleted with the direction rule and the parallel-line rule beside
it: two generators through an apex are told apart by the edge's converged
points, each of which is on one generator (pin
`two_generators_through_an_apex_are_told_apart_by_the_converged_points`:
a band the size of the rival's distance admits both; the converged points
name one). `select_disjoint_parallel_line` is a test-only oracle.
The Stage-4 line relocation (`stage4_correct.rs`, the `Curve::LineSegment`
arm) called `select_disjoint_line_by_distance` for the same choice; it now
reads its line from the edge's converged endpoints with the function Stage
3 uses, and the rule has no reader outside the tests. **State (2026-12-31):
RESOLVED.** The owner's sign-off is not needed for a reading that is no
longer taken; the text below is kept as the record of it.

**Where:** `crates/yang-rs/src/stage3_ssi.rs` — `build_intersection_curves`:
a new `matched > 1` block after the R0072 parallel-line block. Supported by a
refactor of `crates/yang-rs/src/stage4_relocate.rs`: the disjoint
perpendicular-distance interval core is extracted from
`select_disjoint_parallel_line` into `select_disjoint_line_by_distance` (no
parallelism gate); the parallel wrapper delegates to it, staying byte-identical
for its R0072 callers.

**Paper basis:** [#1 Patrikalakis Ch.5] degenerate conic sections of a quadric
cone — a plane through the apex yields a **line pair**. Analytical-primacy
corollary (P8): the exact section is those two lines; `ssi_rs::intersect`
returns both, and the mesh edge lies on exactly one.

**Mechanism / gap closed:** R0008 raised
`AmbiguousCurve { candidates: 2, matched: 2 }` on edge (43,44). Both candidates
are cone generators sharing the apex `(39.56, −187.10, −27.12)`: cand 0 tilts
out of the apex-plane (dir z = 0.036), cand 1 is horizontal (dir z ≈ 0, same z
as the edge endpoints). Both pass `curve_contains_point` only because the cone
chord band is huge — R0008 is a near-flat 88.95° cone, `tol ≈ 2.81`. Neither
existing discriminator resolves it: the tangent pass needs a 0.1 cosine margin
but both generators are ~aligned with the edge near the apex-plane (their
in-plane projections differ only by the small z-tilt); the R0072 parallel-line
tiebreak bails because the generators are NOT parallel (cross-product magnitude
≈ 0.037 ≫ `TAU_MODEL` — they cross at the apex). The edge's endpoints lie on
the true (horizontal) generator to chord accuracy (perp dist ≈ 0.009) while the
false one is a full band away (≈ 2.6), so the SAME disjoint perp-distance
interval criterion as R0072 — a pure position test with no parallelism
assumption — selects the true generator.

**Byte-stability (P9, load-bearing):** the new block runs only when
`matched > 1` survives BOTH existing discriminators AND every matched candidate
is a line AND the intervals are strictly disjoint. Today that state raises
`AmbiguousCurve` (an ERROR), so the block can only convert current ERRORs to
resolved — no CORRECT case can regress. The R0072 parallel path is unchanged
(its wrapper still gates on parallelism before delegating to the shared core;
`r0072_parallel_line_position_tiebreak` green, incl. its NON-parallel → `None`
assertion). Confirmed on the full release corpus: byte-stable (R0008 stays
ERROR but moves walls — see below), no other case changed.

**Result:** R0008 advances PAST the Stage-3 wall to the pre-existing deeper
`Stage-4 relocation region … LocalRefinementRequired` (the §4.5.2 local-
refinement epic, the corpus's largest ERROR cluster). Retiring a Stage-3 SSI
selector wall and exposing the pre-existing deeper Stage-4 layer is the
established increment pattern (cf. N40/N42/N44); the SSI selector is now
measurably more capable (it resolves a real degenerate-conic apex section it
previously refused), verified by the unit oracle.

**Tolerance decisions:** none — no constant introduced or widened. The
selection reuses the existing on-both-surfaces chord band `tol` for membership
and a margin-free, scale-free strict-interval comparison for the tie-break.

**Oracles:** `r0008_cone_apex_crossing_generators_position_tiebreak`
(tests_unit/m5_case_iv.rs) pins the two probed candidate lines + edge endpoints
and asserts `select_disjoint_line_by_distance` returns the horizontal
generator's index (order-independent) while `select_disjoint_parallel_line`
returns `None` (its parallel gate still bails). Mutation-killable: reverting the
crossing block to call `select_disjoint_parallel_line` re-raises R0008's
`AmbiguousCurve`.

**Sign-off:** solo-operator variant (P5), red/green via the new unit oracle
(red before the crossing block, green after) plus the R0008 single-case replay
advancing past Stage-3. Deviation entry per P2 Yang-increment clarification.

### N46 — Exact cylinder∩plane generator-line membership band (R0026, task #164)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**Amendment (2026-12-31, roadmap F4 — an intersection edge is typed after
its points converge; `specs/yang_f4_type_after_convergence.md`).** The Stage-3
site is deleted: a cylinder's generator is the edge's curve when it holds
the edge's converged points (pin
`two_near_generators_of_a_grazing_plane_are_told_apart`). The Stage-4 line
relocation (`stage4_correct.rs`, the `Curve::LineSegment` arm) reads its
line the same way. `cyl_plane_generator_band` is still computed there, as
`LineReloc::band_budget`: how far the line loop lets a vertex travel before
it records a §4.5.1 stop. That travel budget is what this entry now names;
no edge is typed by it.

**Where:** `crates/yang-rs/src/stage4_relocate.rs` — new
`cyl_plane_generator_band(surf0, surf1, tol)`; wired into BOTH line-selection
gates: `stage3_ssi.rs::build_intersection_curves` (the `point_tol` `Line` arm)
and `stage4_correct.rs` (the Stage-4 relocation `line_tol`). Both previously
used `line_band_amplification(…) · tol`; each now prefers the exact band when the
pair is `cylinder ∩ plane`, falling back to the linear factor otherwise.

**Paper basis:** [#1 Patrikalakis Ch.5] a plane **parallel to a cylinder's axis**
sections it into a pair of parallel generator lines; [#24 Yang 2025 §4.3]
surface-pair curve refinement with a Stage-1 chord-band membership test.
Analytical-primacy (P8): the mesh chord point is off the cylinder radially by
`ρ ≤ d_ε`; its exact perpendicular distance to a generator is a **derived**
metric conversion of that same certified band, not a widening.

**Mechanism / gap closed:** R0026 raised
`AmbiguousCurve { candidates: 2, matched: 0 }` on edge (131,197) (reported as
"Stage-3 SSI refinement failed" but actually raised at the **Stage-4**
relocation gate `stage4_correct.rs`, which re-derives the same band). Both
endpoints lie ~`2.99e-3` from the correct generator; the LINEAR band
`amp·tol = (R/√(R²−d²))·tol = 2.934e-3` rejected them by ~2 %. Root cause: the
map from a point's axis-radial distance to its in-plane perpendicular offset to
the generator is `η(radial) = √(radial²−d²)`, and `line_band_amplification`
returns its **tangent slope at radial = R** (`amp = η'(R)`). `η` is **concave**
(`η'' = −d²/(radial²−d²)^{3/2} < 0`), so for a finite `tol` inside the cylinder
the exact offset drop `B_in = √(R²−d²) − √((R−tol)²−d²)` **exceeds** the tangent
estimate `amp·tol` — the gap widens as `d → R` (R0026: `d/R = 0.86`, gap ~7 %).
The exact worst-case membership band (adding the orthogonal out-of-plane budget
`tol`, since a legit point is also within `tol` of the plane) is
`√(B_in² + tol²) = 3.482e-3`, which admits both endpoints while the wrong
generator (11× farther, `3.35e-2`) stays rejected.

**Byte-stability (P9, load-bearing):** the exact band only ever **widens** the
membership test relative to the linear one (it is the tightest *correct* band,
`≥ amp·tol` always). It therefore can only convert current `matched = 0` ERRORs
into resolved selections; a currently-`matched = 1` case stays selected (and if
widening now also admits the second generator, the existing R0072/R0008 position
tie-break picks the strictly-nearer one). Scoped to `cylinder ∩ plane` — the
`cylinder ∩ cylinder` Steinmetz band and `cone ∩ plane` apex-line band are
untouched (`cyl_plane_generator_band` returns `None`, both gates fall back to
the prior expression byte-for-byte). Confirmed on the full release corpus:
byte-stable (R0026 stays ERROR but moves walls — below), no other case changed.

**Result:** R0026 advances PAST the generator-selection wall to the pre-existing
deeper `Stage-4 relocation region around vertex 218 … OffCurveBeyondChordBand`
(the N2 relocation family, same class as R0003/C0065). Retiring a line-selection
band-derivation wall and exposing the deeper Stage-4 relocation layer is the
established increment pattern (cf. N38/N39/N45); the selector is now measurably
more capable near cylinder∩plane tangency, verified by the unit oracle.

**Tolerance decisions:** none introduced or widened as a free parameter. The
exact band is a closed-form consequence of the existing Stage-1 chord band `tol`
(the concave metric conversion `√(B_in² + tol²)`), superseding a first-order
approximation of the *same* quantity. `None` guards (`d ≥ R`, or `R − tol ≤ d`
= merged-generator near-tangency) keep the loud stop rather than widening into
an unresolvable tangency (task #137 territory).

**Oracles:** `n46_cyl_plane_generator_band_{exceeds_linearization,is_load_bearing,
none_guards}` (tests_unit/m5_case_iv.rs), on R0026's probed geometry: the exact
band strictly exceeds the linearization; the linear band REJECTS both legitimate
endpoints off the real ssi-rs generator while the exact band ADMITS them and the
wrong generator stays rejected; and the `None` guards fire for non-cyl/plane,
`d ≥ R`, and `R − tol ≤ d`. Mutation-killable: reverting either gate to
`line_band_amplification · tol` re-raises R0026's `AmbiguousCurve`.

**Sign-off:** solo-operator variant (P5), red/green via the new unit oracles
(linear-band RED / exact-band GREEN in one test, mirroring N39) plus the R0026
single-case replay advancing past the selection wall. Deviation entry per P2
Yang-increment clarification.

### N47 — Coincident relocated-vertex weld before topology emission (defensive producer invariant; render-collapse twin class)

**State:** RESOLVED 2026-11-28 — the weld is deleted (last amendment below). It was DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7; disposition delegated by user 2026-07-17, "no opinion on A/B/C") and never signed.

**Status:** SHIPPED (task #165). Spec `specs/yang_n47_coincident_moved_weld.md`.

**Mechanism.** Stage-4 `stage4_relocate_and_correct` pushes intersection-edge
vertices onto their exact analytic curves (`moved`: circle / ellipse / line /
torus / surface-pair). Two such relocations can *converge* — a near-tangent seam
whose two arrangement vertices both Newton-project onto one intersection point —
leaving two distinct mesh vertices closer than the model coincidence tolerance
`TAU_MODEL·(1+scale)`. Emitted 1:1 into the output B-Rep (`emit_topology`), the
pair is a sub-render-precision output edge that trips kernel-v2's G1 gate far
downstream (`planar triangle collapsed at render precision`).

The existing §4.4.1(b) sub-feature merge misses this population: it scans
TRIANGLE edges and gates on the triangle AREA (`floor²`), so a NEEDLE (two
coincident verts + one far vert — large area, sub-floor edge) is skipped, and a
pair that is only LOOP-adjacent (not a shared triangle edge) is never examined.

**Fix.** A new fixed-point pass `weld_coincident_relocated` (stage4_correct.rs),
run after the §4.4.1(b) merge: scan `moved`×`moved` live-vertex pairs; a pair
within `TAU_MODEL·(1+scale)` (`scale` = max |coord|) is one geometric point —
`collapse_vertex` welds it (victim = higher index).

**Paper basis (P8).** Yang et al. 2025 §4.4.1 / Fig. 11(b)
(`refs/text/yang2025_hybrid_boolean.txt` lines 535–538, 562, 975): *"we remove a
point if it is too close to another … after removing all the points too close to
each other";* *"if an endpoint p … is too close to q, we merge p with q";*
*"Coincident edges and points are merged."* This is the relocation-convergence
analog of that merge.

**Tolerance decisions.** No free parameter. The band `TAU_MODEL·(1+scale)` is the
model's own coincidence tolerance (identical to the stage-5 planarity wall and
every other coincidence test), **10× tighter** than the `MIN_FEATURE_SIZE·(1+scale)`
feature floor, so it admits only sub-(feature/10) coincidences. It only ever
collapses an already-degenerate output edge — not a downstream acceptance band
(P9). Restricted to `moved`×`moved`: it never touches un-relocated arrangement
geometry `boolean()` kept for watertightness (cf. the §4.4.1(b) micro-scale R0091
revert: collapsing un-relocated arrangement geometry there produced a
green-but-wrong χ = −4 output — a `SUPPORTED_WRONG` the internal assay cannot
catch, P9/P10).

**Scope / zero-regression.** Full release corpus **byte-stable: 239 CORRECT /
0 WRONG / 51 ERROR** (identical to baseline; the F0072 ERROR↔TIMEOUT flip is the
known load-sensitive budget artifact, not this change). The pass is a corpus
no-op today — no currently-passing case carries a relocated coincident twin — so
it ships as a *preventive* producer invariant. It directly serves the named
§4.3.3 near-tangency increment (task #137: R0003/R0008/R0026/C0065), whose
convergent relocations onto shared curves are exactly the population this welds.

**Explicitly NOT fixed:** the render-collapse cases that motivated the
investigation (R0012 face 1023 @ 7e-7 / scale 100; R0098 face 599 @ 4e-6 / scale
1900) are NON-relocated Cherchi arrangement twins — they never reach the
relocation stage, so `moved`-restricted welding cannot touch them, and blindly
welding un-relocated geometry is the R0091 `SUPPORTED_WRONG` class. It is NOT
blocked, however: the Cherchi 2022 reference-parity sidecar builds and runs in
this tree (`cargo test -p cherchi-rs --test sidecar_smoke` passes;
`/home/claude/cherchi2022/.../build/mesh_booleans`). Whether these twins are a
native-only arrangement artifact or genuinely present in the exact arrangement is
verifiable by diffing the native vertex set against the C++ reference — the
correct next step for task #166 (the twins are loop-adjacent, not
triangle-adjacent, so the fix lives in the `emit_topology` / `from_yang` loop
domain).

**Oracles:** `tests_unit/n47_moved_weld.rs` —
`relocated_coincident_twin_welds` (a relocated 1e-7 twin collapses, bystander
byte-identical), `separated_relocated_pair_is_not_welded` (a 0.1-apart relocated
pair is untouched), `coincident_but_unrelocated_twin_is_not_welded` (an
un-relocated coincident twin is untouched — the R0091 restriction).
Mutation-killable: dropping the `moved` restriction collapses un-relocated
geometry; widening the band past the feature floor welds real features.

**Amendment 2026-10-16 (cleanup Phase 2a-ii — §4-I8 CONTAINMENT).** The
band alone no longer identifies two vertices. `weld_coincident_relocated`
reads both members' carried surfaces (`carried_surfaces`) and welds only
when the victim's set is contained in the survivor's; when only the reverse
holds the richer vertex survives (a mint is never the victim, so a mint
poorer than its partner declines); when neither contains the other the pair
is two DISTINCT exact points closer than the band and both stay — Yang §4.3's
removal is for "another point on the same loop" (`:535-536`), one curve's
redundant sample. **P0048 CONVERTED** by it (two triple junctions 4.96e-8
apart, three surfaces each; the weld had evicted one face's loop off its
ellipse — kernel-v2's `output ellipse-arc endpoint does not lie on its
ellipse`); corpus 358C / 0W / 11E / 5EE, no other move. Pin:
`tests_unit/n47_moved_weld.rs::coincident_pair_on_distinct_surfaces_is_not_welded`.
The 2026-10-14 directive's "a collapse keyed on the model band alone is
forbidden" now holds for all three §4.3 collapses (N47 here, N56 `subres`
since I1c, N55 by identity — its own amendment).

**Amendment 2026-11-28 — what the weld takes, per pair; the call ahead of
the sweep deleted.** Read with the `weld-pair` lines of `YANG_FIG11B_CENSUS`
(distance, whether the pair is one point within roundoff, whether a mesh
edge joins it), the weld held two populations and no third: pairs that are
ONE POINT within roundoff and that no mesh edge joins, and pairs 1e-9 to
1e-7 apart that a mesh edge does join (this entry's band, wider than the
owner's same-point ruling of 2026-11-25). The first is §4.3.3's "another
point on the same loop" and is taken by the same-point classes, which read
the intersection loop (N55, amendment 2026-11-28; spec
`yang_f2_fig11b_cdt_input_merge.md` §8.12). The call ahead of the §4.5.3
sweep (the "moved × minted" weld) is deleted: all of its same-point pairs
were on one loop, and its band pairs had no customer there. One call is
left, after the sweep and the second class merge: on the corpus it takes 43 band pairs and
3 same-point pairs that no mesh edge joins and that are not on one loop
(P0061, P0062); over the rotation sweep 322 and 9 (P0045, P0061, P0062).

**Amendment 2026-11-28, later — RESOLVED: the call after the sweep is
deleted, and with it the weld.** Switched off in one binary (a temporary
switch, deleted), that call changed nothing that is measured: `cargo test
-p yang-rs` 1,554 passed, corpus `results.json` byte-identical, all 1,870
rotation-sweep lines identical to the hash. Its band pairs are two
consecutive points of one chain 1e-9 to 1e-7 apart, and the segment between
them is taken at Stage 5 by the sub-resolution collapse
(`collapse_subresolution_intersection_segments`, N56) — the same band
`TAU_MODEL·(1+scale)` and the same containment rule, read on R0085 (20
pairs), R0019 (11) and P0007 (5): its probe (`YANG_DOUBLECOVER_PROBE`)
prints 40, 38 and 10 lines there without the weld for 0, 16 and 0 with
it, two more per pair. Stage 4 leaves with those points
in place (R0019: 12,968 triangles for 12,964) and the Stage-5 mesh is the
same from that collapse on. The three same-point pairs on two loops
(P0061 ×2, P0062) are in builds whose result is the same without the weld;
which later step makes them one vertex was not read. The deletion's own
gates: corpus 360C / 0W / 9E / 5EE / 0T byte-identical, rotation sweep 1,386
OK / 102 ERR / 8 DIFF with every line identical, seed 6 189C / 9E / 2T with
no document changing category or signature, rewrite tier and always-on
harness (689 passed) green. `weld_coincident_relocated*` stays under
`#[cfg(test)]` for its pins (`tests_unit/n47_moved_weld.rs`). What this
leaves open is N56's and N81's: the removal at the model tolerance is one
pass now, and it runs after the §4.4.1 update, not during optimization.

**Sign-off:** solo-operator variant (P5); unit oracles (P3/P4) + full-corpus
byte-stability gate (P1 implementation-blind check). Deviation entry per P2
Yang-increment clarification.

### N55 — the `subfeature` weld was Yang §4.4.1(b) all along; retighten its criterion → COMPLIANT always-on merge (recovers R0055/F0056/F0057/F0059; 228C→232C; #169 Phase B)

**State:** DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**A retired weld reinstated compliantly, not a new hack.** #169 Phase B set out
to "wire §4.4.1 mesh-update" as the `subfeature` weld's compliant replacement.
Two findings from grounding it (assay A/B + `YANG_S44B_MEASURE` probe) redirected
the increment:

1. **The §4.4.1 re-CDT path greens nothing.** The re-CDT primitives
   (`replan_degenerate_cylinder_patches`, `remesh_nonmanifold_patches`) are
   empirically 0-conversion corpus-wide (child spec §5c.10: R0038→#137 tangency;
   epic §8e: the non-manifold bucket is near-duplicate/off-plane junction verts,
   →#146). So "wiring the re-CDT" recovers no case. The `subfeature` cases and the
   re-CDT cases are **disjoint** populations.
2. **The `subfeature` merge IS Yang §4.4.1(b).** Fig-11(b) is literally "if a
   split-edge endpoint p is too close to q, merge p with q." The weld collapses
   relocated-triangle vertices — a §4.4.1(b) merge. Measuring the 5 cases it
   greens (`YANG_S44B_MEASURE`): **4 merge points that are identical to f64
   precision** — R0055 (gap ~5e-15 @ scale 58), F0056/F0057/F0059 (gap ~1e-16 @
   scale ~0.25). Those are **exact-dedup merges, which the compliance ratchet
   explicitly KEEPS.** Only **R0072** collapses a genuine sub-feature edge — gap
   ~1e-7 at micro-scale (~2e-4 span) = 0.4 % of the model, the R0091 silent-wrong
   hazard N53 rightly objected to.

**The fix — a scale-relative same-point criterion.** N53's objection was the
*absolute* `MIN_FEATURE_SIZE` floor (which merged both the exact-dedup twins AND
R0072's real edge). Retightening the criterion to the scale-relative working
tolerance `TAU_WORK·(1+scale)` (`is_relocation_coincidence`, 5 orders below
`MIN_FEATURE_SIZE`) separates them exactly: it merges only numerically-identical
pairs and REFUSES R0072's ~1e-7 collapse. The merge is then a compliant,
paper-faithful §4.4.1(b) step, made **always-on** (no longer gated behind
`weld_enabled("subfeature")`; the tag is now inert). The `MIN_FEATURE_SIZE` floor
remains only as the degeneracy *detector* (which triangles are merge candidates),
not the same-point decision.

**Measured (full release assay):** `228C → 232C`, **0 WRONG**, **0 CORRECT
regressions** (per-case diff vs the committed baseline: exactly R0055/F0056/F0057/
F0059 flip ERROR→CORRECT). R0072 correctly stays a loud STOP (its collapse is a
resolution-band decision → routes to the curved-band re-CDT, child spec §5c;
still blocked). Oracles: `tests_unit/n55_s44b_coincidence.rs` pin the
discriminant (machine-ε twins merge at any scale; the R0072 micro-scale edge is
refused; the band is exactly `TAU_WORK·(1+scale)`). All 326 yang-rs lib tests
green.

**Compliance-ledger effect.** `subfeature` leaves the weld set: three welds
remain gated (`f32`, `coincident`, `subres`), all masking the same Stage-0
near-coincident-minting root whose overlay-level fix was refuted (N54). The
honest compliant baseline is now **232C / 0W**. This is the first case-recovering
compliant advance of the climb-back — and it works precisely because §4.4.1(b)
merge of exact duplicates is a *paper operation*, not a tolerance weld. The N53
audit had mis-bucketed it; N55 corrects that with the criterion the paper implies.

**Amendment 2026-10-16 (cleanup Phase 2a-ii).** The directive's
containment rule is satisfied by this merge's own criterion: it fires only
below `TAU_WORK·(1+scale)`, numerical IDENTITY, where both positions lie on
every surface either vertex carries (the carried-surface membership band is
orders wider), so the victim's set is contained in the survivor's by
construction. No code change.

**Amendment (2026-11-25) — the merge's result depends on the order of its
merges at a pinch. No code change.** Measured while trying to make this
merge and the any-edge collapse (N89 item 1) one merge with the paper's
domain: every merge this scan makes has an intersection point at one end
(294 merges over the corpus run, 818 over the sweep's 1,870 builds), so the
domain alone — no triangle-area floor, no `moved` set — would take them
all. Built that way, with the pairs taken in index order, F0060 (an
authored exact tangency) becomes a non-manifold body (WRONG), six unmoved
corpus bodies change (F0060, P0005, P0017, P0027, P0040, P0059), and
`yang-rs/tests/stage6_arc_orientation.rs::pocket_operand_reenters_plain_boolean`
fails. On F0060 the folded merge takes two pairs (1.5e-16 and 9.2e-17
apart) that this scan never takes; the second lies on a membrane that one
of the scan's own merges cancels first, the first was not read. The paper merges points of the CDT's
input (`:557-563`), which has no order; this scan and every other
`collapse_vertex` merge rewrites indices one pair at a time ahead of the
CDT. The scan stays as it is. Its faithful form is a merge inside the
update's CDT input, which is F2's Fig. 11(b) item (N89 item 7).

**Amendment (2026-11-26) — the scan is mostly §4.3.3, and F0060 holds on
two vertices an ulp apart. No mechanism changed.** Each pair this scan
merges, read by the faces its two points carry parameters on
(`stage4_fig11b::pair_kind`, census `YANG_FIG11B_CENSUS`; spec
`specs/yang_f2_fig11b_cdt_input_merge.md` §8): of 294 merges on the corpus
245 join two intersection points on the same faces and 14 a curve's end to
the point beside it — §4.3.3's "we remove a point if it is too close to
another point on the same loop" (`:535-536`) — 33 are Fig. 11(b)'s pair (an
operand vertex on a boundary curve, the intersection point on that curve)
and 2 a vertex inside a face beside the curve (`:563-564`). Over the
sweep's 1,870 builds: 631, 100, 147, 3, and 3 pairs at one corner of both
operands whose two vertices are recorded on different faces. So this entry's
title names the smaller part: five merges of six are the removal N47 and N56
record, made here at the roundoff band and for points the relocation did not
move (195 of 205 same-faces class edges on the corpus join two such points).
The figure's reading is corrected in the spec (§1): p is a vertex of ONE
operand on a boundary curve of it.

The 2026-11-25 amendment's two F0060 pairs are not on a membrane by
accident of order alone, and they are not at a crossing of the two ellipses
(the spec's first reading, corrected in its §7): they are the ends of the
two lines along which B's lateral is tangent to A's caps
(`specs/yang_tangency_pinch_split.md` §0a). With every class merged the
kernel still emits four closed solids, and the two edges the watertight
oracle then reports are each a half of a pinch line used by four triangles
of four faces, two per sheet (`ASSAY_WATERTIGHT_PROBE`). F0060 is CORRECT
today because each line end is left as two vertices 1.5e-16 and 9.2e-17
apart, which the oracle's exact-bit edge pairing keeps apart; the harness
pins that two shells sharing an edge fail
(`oracle.rs::euler_characteristic_two_shells_sharing_an_edge_still_fail`).
What a line pinch is emitted as, and what the oracle accepts, is put to the
owner (spec §8.3; the paper has no tangency along a curve). The merge is not
wired before that ruling.

**Owner ruling, 2026-11-26 (prose sign-off, A15.7: "approved, go
ahead with your recommendation").** A solid pinched along a line is emitted
the way a solid pinched at a point already is: each sheet holds its own copy
of the line's vertices and edges, at identical positions, and each sheet is
a closed manifold shell. The paper is silent (its intersection curves are
regular, `:561-562`; its tangent case is an isolated point, §4.3.3), so this
is the recorded choice for `docs/kernel_1_0.md` gate 3.7's "tangency along a
curve". The harness reads it by the B-Rep, not by position alone: a mesh
edge used four times is two sheets only where its four triangles lie in four
faces and pair, in exactly one way, into two pairs that cross the edge in
opposite directions and whose faces share a B-Rep edge
(`oracle::line_pinch_sheets`, `check_watertight_mesh_with_sheets`,
`check_mesh_euler_characteristic_with_sheets`). A four-use edge without
that backing still fails
(`oracle.rs::euler_characteristic_two_shells_sharing_an_edge_still_fail`,
`::a_four_use_edge_the_brep_does_not_back_still_fails`).

**Amendment (2026-11-26, later) — the scan is DELETED; the same-point
classes are merged in its place, all at once (F2, spec §8.6).** At the
scan's site, before the §4.4.1 update,
`stage4_fig11b::fig11b_vertex_classes` forms the classes (vertices joined by
a mesh edge, one end an intersection point, the same point within
`TAU_WORK·(1 + scale)`, owner ruling 2026-11-25) and
`collapse::merge_vertex_classes_with_bounds` rewrites every victim onto its
class's survivor in one step, cancelling the opposite-winding triangle pairs
once, after every class is applied; the classes are formed again until none
is left. The result no longer depends on the order of the pairs (the
2026-11-25 amendment), and the scan's sub-`MIN_FEATURE_SIZE²` triangle
test, `moved` set and per-merge membrane cancellation are gone.

Measured (release; baselines of `1951452d`): corpus 360C / 0W / 9E / 5EE /
0T unchanged, `results.json` moving in one detail string (R0099); 296
merges on the corpus (the scan's 294 and F0060's two pinch-line ends, which
F0060 now passes on by the owner's line-pinch reading, not on two vertices
an ulp apart); over the 1,870 sweep lines 1,379 OK / 106 ERR against 1,378
/ 107 — F0059 m2 converts, F0059 m3 stays an ERROR with another refusal,
and 39 lines differ in mesh hash, mesh volume's sixth digit or distance to
the reference only; seed 6 189C / 9E / 2T with no case moved; rewrite tier
and CI's always-on harness (683 passed) green.

**What stays a deviation.** (i) The merge is still an index rewrite ahead of
the update's CDT, not points merged in the CDT's input (`:557-563`): a patch
the update refuses on its d(T) budget (N106) keeps the rewritten triangles.
The CDT-input form (spec §3.3, increment 2b) waits on N106. (ii) A survivor
keeps its own face record, not the union of its class's (the rank picks a
conic endpoint on two faces over a curve end on three in 10 corpus classes).
(iii) A class needs a mesh edge between its points. **F0059 m3** shows the
gap: at each of the two points where its two ellipses cross (equal
cylinders, tangent there) the output holds two vertices 4.5e-16 and 4.3e-16
apart that no mesh edge joins — one per branch — and kernel-v2's render gate
refuses the face whose loop passes both (`TessellationFailed … "patch
triangle collapsed at render precision"`; before, the same build ended
§4.5.2 with two `IllegalIntersection` sites unresolved). Two intersection
points of two DIFFERENT curves at one position are named by neither §4.3.3
(same loop) nor Fig. 11(b); it is the singular point of a tangent crossing
and a customer of the degenerate-contact matrix (`docs/kernel_1_0.md` gate
3.7). Loud today.

**Amendment (2026-11-28) — the merge runs first right after the relocation
(F2 sub-step split, spec §8.10, N81).** `merge_same_point_classes` is the
one pass; it is called once the relocation is done and again at the old
site ahead of the update. A Stage-1 minted junction ranks above every
relocated point as survivor. Corpus: 334 merges at the first call, 33 at
the second; `results.json` byte-identical to the commit before. The three
deviations above stand.

**Amendment (2026-11-28, later) — the classes read the intersection loop.**
§4.3.3 (`:535-536`) removes a point "too close to another point on the same
loop"; the classes read only the two ends of a mesh edge, and the pairs
left over were taken by the N47 weld. Censused (spec §8.12): of the weld's
same-point pairs ahead of the sweep that no mesh edge joins, 21 of 22 on
the corpus and 117 of 121 over the rotation sweep have both ends on one
connected run of intersection edges, 2 to 33 edges apart — the tips of a
second strand of one curve that the relocation lands on a corner the loop
already holds. `stage4_fig11b::same_point_classes` now puts two
intersection points of one intersection loop (a connected run of mesh
edges with a triangle of each operand) in one class when they are one
point within the band, with or without a mesh edge between them; Fig.
11(b)'s pairs are still the two ends of an edge. The weld's call ahead of
the sweep is deleted (N47).

Two readings in it are this kernel's; the owner signed both on 2026-11-28
(prose sign-off, A15.7: "approved, continue"):

- *The loop.* The paper's loops are the mesh intersection's (`:303-309`);
  "one connected run of intersection edges" is the reading taken, so two
  curve segments that meet at a corner are one loop.
- *A line pinch.* The owner's ruling of 2026-11-26 holds one copy of a line
  pinch's vertices per sheet. The loop passes such a point once per sheet,
  so two vertices of one pinch point are never put in one class by this
  reading, and a point of the loop that lands on a pinch point joins the
  first sheet's vertex in index order (P0053). The paper has no sheets.

Measured against the kernel before it: yang-rs 1,550 passed (4 new);
corpus 360C / 0W / 9E / 5EE / 0T (one detail string, F0060); rotation
sweep 1,386 OK / 102 ERR / 8 DIFF for 1,383 / 103 / 10 — F0059 under
motion 3 (two crossing-point vertices no mesh edge joins) ERROR → OK,
F0055 under motions 0 and 1 quiet mismatch → OK, none worse. Class merges
405 on the corpus (88 between two vertices no mesh edge joins, in 9 cases)
and 2,280 over the sweep (951, in 18 cases); no pinch vertex is merged
with its copy. Prospector seed 6 189C / 9E / 2T with
no document moving; WASM rebuilt; rewrite tier and always-on harness (689
passed) green.

Pins: `tests_unit::s441_fig11b_classes::two_points_of_one_loop_are_one_class_without_an_edge_between_them`,
`two_points_of_two_loops_form_no_class`,
`the_sheets_of_a_line_pinch_are_never_one_class`,
`the_class_merge_removes_a_point_of_the_loop_no_edge_joins`.

### N56 — `coincident` and `subres` are genuine Yang §4.3 operations; reinstate them → 232C→240C, 0W; `f32` is the sole real hack (redundant + regresses C0036) — the N53 audit substantially over-retired (#169)

**State:** OPEN (2026-11-30). The band's reading is signed by the owner (below); the removal for a build with no optimization and the parts the signature does not cover stay open. Before: DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); P5 solo-operator convention ratified by delegation (batch B).

**The correct audit test is "is it in the Yang paper?", not "does it use a tolerance."** N55 showed `subfeature` was §4.4.1(b) mis-classified as a hack. Applying the same lens to the other three retired welds (paper cross-check + per-case assay + `YANG_DOUBLECOVER_PROBE` magnitudes) shows N53 over-retired: two of the remaining three are also paper operations.

**Yang §4.3 (`refs/text/yang2025_hybrid_boolean.txt:535`):** *"During optimization, we remove a point if it is too close to another point on the same loop."* This is a first-class paper operation — collapsing redundant intersection-curve points. Two of the retired welds ARE this:

- **`coincident`** (`weld_coincident_relocated`, N47): merges two `moved` (relocated-onto-the-analytic-curve) verts within `TAU_MODEL·(1+scale)` — both on the curve, so a faithful §4.3 redundant-point removal. Already scale-relative. Measured **0-conversion** on the corpus (preventive near-tangency infra for #137) but genuine Yang. → **reinstated always-on** (un-gated).
- **`subres`** (`collapse_subresolution_intersection_segments`): collapses an intersection-curve SEGMENT (both endpoints on the curve) below the model-coincidence resolution — §4.3 again. Its criterion was the **absolute** `TAU_MODEL²` floor N53 flagged; retightened to scale-relative `TAU_MODEL·(1+scale)` (the N55 pattern; `YANG_DOUBLECOVER_PROBE` shows its collapses are ~1e-8…1e-7, genuinely sub-resolution, R0088 at ~1e-13). → **reinstated always-on** (un-gated).
- **`f32`** (`weld_f32_render_twins`, N50): keys on **f32 render precision** (a downstream kernel-v2 tessellation-gate identity), which is NOT a geometric same-point test and appears nowhere in the paper. Two verts can be f32-identical yet geometrically 1e-6 apart. Enabling it **regresses C0036** (its blind bit-collapse destroys the exact 3-plane corner that `subres`'s plane-incidence-richer survivor rule preserves). → **stays retired** — the sole confirmed hack. It is now also **redundant**: everything it greened is recovered by the paper operations below.

**Measured (full release assay, both reinstated together):** `232C → 240C`, **0 WRONG**, **0 CORRECT regressions** (per-case diff vs the committed baseline: exactly R0012, R0098, R0076, R0088, F0078, F0079, F0084, F0090 flip ERROR→CORRECT — 8 cases). `subres` alone accounts for R0076/R0088/F0078/F0079/F0084; the render-collapse cases **R0012/R0098/F0090** — which N48/N54 diagnosed as needing a Stage-0 upstream fix — are recovered by the COMBINED §4.3 dedup (`coincident`+`subres`) with no `f32`. R0012 and R0098 were re-confirmed individually as `SUPPORTED_CORRECT` / "all checks passed" (volume/bbox/χ, not just watertightness) — so these are metrically correct, not the χ=−4 false-green N48 feared from the *blind* weld. The geometric §4.3 dedup is the right tool; `f32`'s blind collapse was the wrong one.

**The big correction.** Of the 13 cases N53 retired as "false greens via non-compliant welds," **12 recover compliantly** — 4 via §4.4.1(b) (N55) and 8 via §4.3 (N56) — all genuine Yang paper operations. Only **R0072** stays a loud STOP (a real ~1e-7 micro-scale collapse → curved re-CDT, child spec §5c). So the corpus returns to **240C** (vs the pre-retirement 241C; the 1-case gap is R0072, correctly not force-merged). The N53 premise — "these 13 are tolerance hacks masking upstream defects" — was largely wrong: they were paper operations (§4.4.1(b) merge, §4.3 curve-point dedup) applied with occasionally-imperfect criteria. The compliance ratchet still holds — nothing silently wrong, `f32` (the one real hack) stays out — but the lesson is that **"uses a tolerance" ≠ "is a hack"; the paper prescribes tolerance-gated merges, and those are desired.**

**Effect on N54/#170.** The render-collapse cases R0012/R0098/F0090 that #170's Stage-0 event-column canonicalization was chasing are now recovered by §4.3 dedup at Stage 4/5 — the paper's own mechanism for near-coincident mesh-boolean output. The Stage-0 minting is expected geometry (N48 sidecar-certified the C++ reference mints the same near-coincident points), and §4.3 dedup — not an upstream Stage-0 change — is the paper-faithful response. #170's overlay-canonicalization approach is therefore **moot for these cases**. `f32` remained gated behind `YANG_WELD_ENABLE` as a historical A/B artifact until the §4.4.1 epic's I4-1 (2026-08-15) deleted the arm and the `weld_enabled` gate entirely (it was redundant and harmful); `weld_f32_render_twins` survives as a unit-tested banked primitive.

**Amendment 2026-10-16 (cleanup Phase 2a-ii).** Both §4.3 operations of
this entry now carry §4-I8 containment: `subres` since KV15b I1c (P0060,
2026-10-13), `coincident` (= N47's weld) since 2026-10-16 — see N47's
amendment (P0048 CONVERTED).

**Amendment 2026-11-29 (roadmap F2, the Stage-4 sub-step split; spec
`yang_f2_fig11b_cdt_input_merge.md` §8.16).** `subres` is the one pass of
this entry left (`coincident` is deleted, N47 RESOLVED), and it ran at
Stage 5: after the §4.5.3 sweep and after the §4.4.1 update, where the
paper removes such a point "during optimization" (`:535-536`). It is now
made in Stage 4, right after the same-point class merge
(`stage4_correct/collapse.rs` `remove_model_tolerance_curve_points`, which
reads the curves from the mesh), for every build that enters Stage 4. The
pairs, the band and the containment rule are unchanged.

Measured in one binary with a temporary switch (deleted), one line per
removal: on the corpus the Stage-5 call took 254 pairs in builds with a
curved intersection and 28 in builds whose intersection curves are all
lines. At the Stage-4 site the collapse takes 284: 30 more in eight cases
(R0070 14, R0095 5, R0091 3, P0017 2, P0020 2, R0019 2, P0047 1, R0061 1)
— pairs within the band when the relocation is done and gone by Stage 5 —
and five for five in P0007, two of them other pairs. There the §4.5.3 sweep
removes a reversed point beside a corner, which joins the corner to the
next two points of the curve (5.310e-8 and 9.796e-8 from it); Stage 5 took
both into the corner. Stage 4 reads the curve before that edge exists,
merges the two points with each other (4.486e-8), and the one left stays
9.796e-8 from the corner. No paper step removes a point after §4.5.3 for
being close; P0007's result is the same. The landed code's gates: `cargo test
-p yang-rs` 1,548 passed (4 new, `tests_unit/s433_model_tolerance_removal.rs`);
corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical; rotation
sweep 1,386 OK / 102 ERR / 8 DIFF with no status moved and 11 lines
differing in hash only (P0007 ×5, R0095 ×5, R0070 ×1); seed 6 189C / 9E /
2T with no document changing category or signature; rewrite tier and
always-on harness (689 passed) green.

Two things stay open under this entry. *The band:* the owner's ruling of
2026-11-25 reads "too close" as one point within roundoff
(`TAU_WORK·(1+scale)`); `TAU_MODEL·(1+scale)` is wider, and its reading as
the paper's d_p is signed since 2026-11-30 (below). *The
builds with no optimization:* a build whose intersection curves are all
exact lines enters neither Stage 4 nor the construct pass, and its removal
(28 on the corpus: F0069, F0072, R0012, R0098, P0060, R0076, R0081) is
still made at the Stage-5 driver — a removal the paper's optimization does
not hold, since these points are not optimized.

**Amendment 2026-11-29, the band measured (spec §8.17; nothing landed).**
With the removal switched off in one binary (temporary switch, deleted) for
the builds that enter Stage 4: corpus 356C / 1W / 12E / 5EE / 0T. P0007 is
WRONG (112 degenerate render triangles on an emitted body); P0005, R0019 and
R0085 stop in kernel-v2 `TessellationFailed` (a patch triangle below render
resolution). Rotation sweep 1,377 OK / 111 ERR / 8 DIFF, P0005, P0007 and
R0085 failing under motion. `cargo test -p yang-rs` is the same 1,548. Off
for the lines-only builds as well, the corpus file is the same as with it
off for Stage 4 alone; the sweep was not run in that mode. The removal
takes 312 corpus pairs in 25 cases, 1e-10 to the band apart, none within
the same-point band.

**Sign-off requested (A15.7, prose with the paper's words).** The paper
does not say how close "too close" is in §4.3.3 (`:535-536`). It names one
distance tolerance: "The distance tolerance in our paper is uniformly set
to d_p and is specified as 10⁻⁷ in our experiments" (§5, `:743-745`), the
same d_p at which both optimizations terminate (`:535-537`). The reading
proposed for signature: §4.3.3's "too close" is *closer than d_p*, carried
as `TAU_MODEL·(1+scale)` the way §4.3.4's bounds already carry it (N58) —
so this removal is the paper's, at the paper's tolerance, and the
roundoff ruling of 2026-11-25 stays where it was made, on Fig. 11(b)'s
merge (`:562-563`). **Signed by the owner 2026-11-30** ("approved,
continue", in reply to a report that listed this ruling as one of two
needed). What the signature does not cover: the `(1+scale)` factor (the paper's d_p is one
number; its precision figures are relative to the model's AABB diagonal,
`:819`), the min-index survivor, and the containment rule (§4-I8).

### N57 — #178 sub-resolution coplanar-gap STOP: two DISTINCT parallel cross planes inside the detection band reject loudly (C0111/C0113 silent dissolve → typed ERROR; corpus 0 WRONG)

**State:** DELEGATED (re-graded 2026-10-14; A15.7 — a P5 self-sign certifies safety, not faithfulness) — self-signed under the P5 solo-operator convention
(ratified by delegation 2026-07-17): red/green oracles
(`tests_unit/n178_subres_coplanar.rs` ×5 + the yr27 Finding-2 pair + the
real-model `bearing_recess_mm_regression`) + full release assay with
per-case diff = exactly {C0111, C0113} WRONG→ERROR, **0 WRONG
corpus-wide**. Reversible if the user forms a different opinion on the
contract line.

**Spec:** `specs/yang_178_subres_coplanar_gap_stop.md`. **Task:** #178
(findings C0111-F1/C0113-F1, corpus expansion #176).

**Paper relation:** an EXTENSION the paper does not specify. §4.5.5 assumes
coplanar faces are coplanar; the implementation's near-band
(`max(TAU_MODEL, scale·TAU_WORK)`, itself the N-series femto-twin
accommodation) admits pairs the paper never contemplated: two genuinely
DISTINCT parallel planes separated by a sub-resolution gap. The overlay then
silently dissolves the interposed feature (C0111: 1e-8 wall @ mm body,
C0113: wall exactly TAU_MODEL — χ 0→2 with green watertight/volume oracles;
also the yr27 "hover" direction: two solids 1e-8 apart welded into contact).
The `MIN_FEATURE_SIZE` input contract (A14) makes such input out-of-contract;
P10 requires the loud STOP, not the silent weld (R0091 class).

**Mechanism:** `scan_near_coplanar` classifies each matched cross pair's
orientation-aligned offset gap `|d̂a − s·d̂b|` against the
coincidence-authoring noise line **`band/100`** (absolute floor
`TAU_MODEL/100 = 1e-9`). Below the line the overlay path is
byte-identical: bit-exact pairs (gap 0, 211 of 318 corpus detections),
chained femto twins (corpus max 2.7e-12 at scale ≈ 4944), and REAL
producer residuals (2.235e-10 — the mm-scale bearing recess,
`bearing_recess_mm_regression`). Above it →
`YangError::SubResolutionCoplanarGap { face_a, face_b, gap, band }` before
any overlay work — kernel-v2 maps it to the loud `BooleanFailed`, NOT
`UnsupportedCoplanar` (input-contract violation, not a capability gap).
Probe: `YANG_COPLANAR_PROBE=1` now prints every detected cross pair
(`cross-pair` tag: band, gap, subres flag, surfaces).

**Calibration note (P10 record):** the first line attempted,
`TAU_WORK·(1+scale)` (~1e-12), separated the CORPUS populations with ≥40×
margin but was **refuted by the real-model regression**
`bearing_recess_mm_subtract_succeeds` (full tier): real app-chain
intended-coincidence arrives ~2 orders above kernel femto noise (the
documented "~1.5e-10 residual @ 1e-2 scale" class). `band/100` sits 4.5×
above the bearing residual and 10×/100× below the C0111/C0113 rungs; no
corpus gap lies between 2.7e-12 and 1e-8, so corpus verdicts are
line-insensitive in that window. Consequence: the yr27 Finding-2 r=1e-10
hover fixture stays in the WELD class (original behavior); only r=1e-8
flips to the STOP.

**Measured:** corpus-wide gap survey (311 cases) + full release assay:
248C/2W → **249C/0W/58E** (the +1C and two TIMEOUT→ERROR shifts are the
known F0072/F0085/F0090 timeout-artifact cases resolving on an unloaded
box, verified against their triage-documented honest states). First 0-WRONG
corpus since the #176 exposures — the #174 ratchet can bind corpus-wide.

**Supersession note:** the yr27 Finding-2 r=1e-8 fixture asserted the OLD
aspiration (snap a genuine 1e-8 hover into contact); it now asserts the
typed STOP (`near_partial_overlap_residual_1e8_stops_loudly`). The r=1e-10
fixture stays in the weld class (below the line, the bearing-residual
population) and keeps its original weld-and-resolve assertions, for which
the Finding-2 keyed-membership machinery remains load-bearing.

**Known follow-ups (recorded, not shipped):** the coincident-CYLINDER pair
path (`PairCylinder`) has the same theoretical hazard (two coaxial
cylinders radius-separated by a sub-resolution gap); no corpus case
exercises it — per the coverage directive a corpus case must land before
(or with) that STOP. Tilt-only sub-resolution wedges (condition 2's
`sin·ext` band) likewise have no corpus exposure.


### N58 — §4.4.1 polyline chain decimation (formerly also the #169 P3b inc-4c post-merge fan re-triangulation and seam-order canonicalization)

**Amendment (2026-11-24, roadmap F2 "retire the repairs it subsumes") —
`repair_fan_cluster` is DELETED.** `retriangulate_collapsed_fan_regions`,
`repair_fan_cluster`, its seam-run canonicalization (`seam_run_params`) and
its §4.3.4 sample drop are gone from `stage4_correct/collapse.rs` (about
1,470 lines, with 7 unit tests of the deleted functions; the fold fixtures
are kept and now pin the update, `tests_unit/s441_fold_rebuild.rs`). The
pass applied §4.3.4 in reverse on local triples; that half of this entry's
debt goes with it. The chain decimation below is what stays OPEN.

- **What the pass repaired, measured** (P0020, its one load-bearing corpus
  customer; a release binary with the pass switched off, the non-manifold
  edge census at each Stage-4 checkpoint, a link-condition census in
  `collapse_vertex`). In the run the §4.5.2 loop adopts (density 2) no edge
  is over-covered after relocation. The moved×mint weld leaves one, which
  the §4.5.3 sweep removes. `trim_beyond_corner_phantoms` (N112) then merges
  152 relocated points into Stage-1 mints; 16 of those merges carry the
  point across a common neighbour (the two share a neighbour that is no
  apex of a triangle on their edge), and three edges end with four triangles
  each — two one way, two the other, all on the cylinder A:2, each edge
  joining two mints (0.012 to 0.068 long). The triangles lap over each
  other: a FOLD. Without the pass the update refused that one patch
  (`DomainChart { refusal: NotManifold }`, 266 of 267 patches rebuilt), the
  fold reached the emitted mesh, and the build stopped loudly
  (`NonManifoldMesh`, "3 over-covered edge(s)") at every density to the
  ceiling.
- **The paper's operation.** §4.4.1 merges the points of the curve and then
  triangulates: "through CDT we obtain valid discretizations of the trimmed
  meshes" (`:557-562`). It never holds triangles that an index rewrite left
  lapping. The update now does the same with them (N2, amendment of the
  same date): the patch chart develops a folded patch, the whole-patch CDT
  replaces the lapping triangles like any others, and a patch the d(T)
  budget refuses (N106) had the lapping part alone replaced by the CDT of
  that part's own boundary (`rebuild_patch_folds`, deleted 2026-11-29 with
  no build left that it rebuilt — N2).
- **Measured.** With the pass switched off and the update's fold rebuild in
  place, in one release binary: the corpus unmoved and under four rigid
  motions, 1,870 builds, every sweep line identical to the baseline, hash
  included. P0020 unmoved and under motion 3 are the builds the pass
  repaired in a run that is adopted; the update rebuilds the folded part of
  the same cylinder patch (580 → 574 triangles, 578 → 572) and emits the
  same bodies. P0044 under motion 2, where the pass repaired six clusters,
  builds the same body without it and without the fold rebuild (a run the
  loop discards). Corpus and seed 6: see the roadmap §5 row of this date.
- **What the pass did that nothing replaces.** Its seam-run reordering by
  curve parameter (plane × plane, plane × cylinder) and its §4.3.4 sample
  drop had no customer in the 1,870 builds: a misordered run on the curve
  is §4.5.3's (`sweep_reversed_intersections`, paper order since
  2026-10-16), and a straight chain the relocation put out of order is read
  by the update (`seed_fig11a_chain_folds`, N2). Its render-floor
  postcondition (a new triangle thinner than f32 precision bailed the
  cluster) is not carried over: the update's CDT has no such gate, and
  `validate_relocated_triangles` reads a degenerate triangle after it.
- **Not read.** P0020 moved rigidly stops loudly under three of four
  motions, before and after this change, on an unrelated face
  (`s6-boundary-walk-no-start` on B:333 in every refined run, no fold in
  those runs): an open tail row, see `docs/yang_tail_triage.md`.


**State:** **OPEN** (reopened 2026-10-30 by the reviewer audit of F2 Step 1: the 2026-07-21 user directive ratified only a predicate swap inside `repair_fan_cluster`, and the later decimation work had been appended under `RESOLVED`). `repair_fan_cluster` is deleted (amendment above). Open debt: `stage4_chain_decimate::decimate_patch_chains_441` is decimation of dense arrangement polylines by forward §4.3.4 endpoint subdivision rather than §4.3.4 parameter-domain midpoint insertion (`:579-583`); `d_p = TAU_MODEL·(1+scale)` is scale-relativized (`4.3-24`); a closed loop with no operand vertex keeps a world-frame `point_cmp` start sample; class-(b) straight operand-edge vertex elision is separately ledgered as **N105**.

*Historical 2026-07-21 user directive (scoped to `repair_fan_cluster` predicate swap):* the user reviewed the original
render-floor criterion and DIRECTED the swap to the paper's own
curve-refinement acceptance bounds (`paper_chain_sample_redundant`): a relocated seam sample m between kept
chain neighbours p, q in `repair_fan_cluster` is dropped iff **h < d_p·10², l < d_p·10³,
α < π/18** (arc height, chord length max(|pm|,|mq|), turning angle) —
matching the §4.3.4 termination bounds
(`refs/text/yang2025_hybrid_boolean.txt:586-592`), with
d_p = 1e-7 (`:744-745`) scale-relativized to d_p = TAU_MODEL·(1+scale). Eligibility fencing
unchanged (`moved`, non-mint, single-pair, all-triangles-in-region). The
earlier render-floor criterion (flagged here as N50-adjacent) was retired
from the drop path; the render floor survived only in the fail-closed
postcondition (reject-only, never a merge). Measured under that
criterion: R0061 gate-ON SUPPORTED_CORRECT (all checks); 4 predicate
red/green pins (each bound individually violated → keep); full-assay
ledger in the inc-4c-2b commit. History preserved below for the audit
trail.

**Spec:** `specs/yang_169_p3b_inc4c_fan_retriangulation.md`. **Task:**
#184 (parent #183/#169).

**Paper relation:** §4.4.1 "the triangulation is updated accordingly" —
the merge ops (weld/trim) existed without their triangulation-update
half, and the stacked collapses manufactured non-manifold fan folds.
§4.3/§4.3.4: point removal on intersection polylines is core paper
machinery ("remove a point if it is too close to another point on the
same loop", `:535-536`; the reversal handler "repetitively remove[s] the
next point and reconnect[s] the curve", `:746-748`), and the drop's
criterion is now the paper's OWN refinement acceptance test with the
paper's OWN d_p. The one thing the paper never faces is the misorder
itself: its polylines are built by parameter-domain midpoint subdivision
(`:579-583`) and are ordered by construction — the disorder this pass
sorts out is an artifact of the port's N2 relocation-only Stage 4, and
the canonicalization restores exactly the ordered-by-parameter state the
paper's pipeline maintains natively.

**2026-09-22 addendum — the same criterion at the OUTPUT (R0085).** The
ratified §4.3.4 acceptance test now also governs the emitted B-Rep's
intersection runs (`stage5_chain_decimate`, after the I5-1b merge; spec
`yang_434_output_chord_refinement.md` "Stage-5 chain decimation"): an
interior run vertex with exactly 4 loop-edge uses on 2 faces whose two
edges are A×B intersection edges of one descriptor is dropped iff the
paper's h/l/α test holds between its kept neighbours — the output
polyline is then one the paper's refinement would itself terminate at,
and the arrangement's grazing-facet density (R0085: 69 splits of one
generator, pair-chain vertices 3e-7 apart) never reaches kernel-v2 as
edge endpoints. A second, STRICTER class covers the sub-resolution
subdivision points of a straight operand edge (no intersection edge
attached; R0085 op 2's gear cap∩flank edge at 2e-5 … 1e-4): dropped only
when on the segment through their kept neighbours to working precision
(`h ≤ TAU_WORK·(1+scale)`) within the same chord bound — a corner of the
operand's own profile never qualifies. Both classes are port conventions
in the paper's terms, not new tolerances: the paper's polylines carry no
such points because they are built by parameter-domain subdivision
(`:579-583`), and its input edges are never split by a ruled-out mesh
crossing.

**2026-10-28 / 2026-10-30 update (Roadmap F2 / N81, N105) — `stage5_chain_decimate` deleted, re-sited into §4.4.1 (`stage4_chain_decimate::decimate_patch_chains_441`), and switched to forward §4.3.4 endpoint subdivision.** Post-emission B-Rep polyline decimation (`crates/yang-rs/src/stage5_chain_decimate.rs`, called after `emit_topology` at `stage5_topology.rs:6796`) mutated emitted B-Rep loops without updating `mesh.tris`, applied §4.3.4 in reverse by greedy triple-drop (never re-checking the kept chord against earlier dropped samples, so output depended on walk direction), and ordered closed runs from `min(u32 vertex index)`, shifting compact vertex-index parity under full-arrangement numbering (`N80` I3b). Replaced by `crates/yang-rs/src/stage4_chain_decimate.rs::decimate_patch_chains_441` (called at `stage5_topology.rs:1035` immediately before `emit_topology`), returning `Result<DecimateStats, YangError>`:
- **Forward §4.3.4 (`kept_positions`, `:575-593`):** starts from the run's endpoints `[0, n - 1]` and recursively subdivides at `m = (i + j) / 2` whenever `l = |p_i - p_j| >= d_p·10³` or any interior sample `k ∈ (i, j)` violates `h(p_i, p_k, p_j) < d_p·10²` or `α(p_i, p_k, p_j) < π/18` (`TAU_WORK` collinearity on class-(b) straight operand-edge runs, ledgered separately as **N105**). Open-chain kept subsets are strictly independent of walk direction (`s434_chain_decimate::forward_434_open_chain_is_independent_of_walk_direction`).
- **Closed-chain anchoring & stated world-frame residue:** closed runs containing one or more surviving authored operand `BRepVertex`es split at all such geometric anchors (`closed_chain_decimates_with_operand_anchor_and_unanchored_antipode`). Only closed runs with `0` surviving operand `BRepVertex`es pick their initial anchor sample `s_0` by `point_cmp` (`(x, y, z)` lexicographic minimum) plus its farthest-chord antipode `s_far` — deterministic and vertex-renumbering-invariant (`closed_chain_is_invariant_under_vertex_renumbering`), with world-frame rotation dependence openly stated as open debt until parameter-domain §4.3.4 construction replaces arrangement-polyline decimation.
- **Conformal patch rebuild & loud invariants:** touched patches rebuild fan by fan (`rebuild_decimated_patch_fans`, each fan by `stage4_construct::rebuild_fan_domain` on the parameter domain of the patch's surface, every surface — 2026-12-05, `specs/yang_f2_patch_chart.md` §9) or, where a fan is refused or the result is not certified, by the whole-patch CDT on the same chart (`stage4_construct::rebuild_patch_domain` — N122; 2026-11-20), updating `mesh.tris`, `TriangleAttributionMap`, and `TriangleSideLabelMap` in lockstep. The `Surface::Sphere` skip is retired with it (2026-11-20): a sphere patch reaches the whole-patch rebuild like any other, and declines only as that rebuild does — a pole on its boundary (`DegenerateOnCycle`) or the d(T) budget (N106). Corpus held, no category move, geometry moved on R0019 and R0081 only; the whole-patch fallback ran 63 times in 15 cases (19 rebuilt, 36 refused by the d(T) budget, 6 not certified, 2 crossing cycles; 7 of them torus patches, none sphere). Named census fields on `DecimateStats` (`declined_loop_floor`, `declined_discontinuous_patch`, `declined_patch_rebuild`, `skipped_discontinuous_loops`) count every non-fatal decline, while broken invariants (`PatchPartitionMismatch`, `UnclassifiedCycleEdge`, `FixpointStall`, `BoundaryLeak`, `BatchWritebackFailed`) fail loudly via `YangError::Stage4ChainDecimateFailed` (`s434_chain_decimate`, `13/13` unit pins).

### Batch C — scope (D14)

#### D14 — No NURBS / Bézier surface support; only analytic primitives

**State:** OPEN — reopened by the user 2026-10-27 (see Decision below). History: DELEGATED (re-graded 2026-10-14 from PERMANENT-by-delegation; A15.7) — disposition delegated by user 2026-07-17 ("no opinion on A/B/C"); scope recorded: analytic primitives only, NURBS/Bézier out of scope until explicitly reopened (batch C).

**Status:** OPEN. NOT signed off.

**Decision (user, 2026-10-27): REOPENED — analytic-only is not the end
state.** The scope itself was defensible (analytic surfaces are a subset of
NURBS; closed-form SSI is exact), but it was never decided — it came from the
2026-07-17 delegation — and it was implemented the costly way: instead of
analytic surfaces as instances of the generic parametric surface the paper's
pipeline assumes (§4.1 parameter-domain discretization with Theorem A, §4.2.2
Gauss maps from normals, §4.3 Newton on s(u, v)), the stages dispatch on the
five types (Stage-1 tube / frustum / chart / universal-cover / azimuth-zipper
meshing, surface-pair sample arms, type-enumerating checks) — much of what the
faithfulness cleanup now retires. It also blocks loft (`specs/loft.md`) and
caps exact STEP ingestion (SI5) at analytic faces. **Resolution path:**
roadmap F5 — a generic parametric-surface interface that every stage reaches
surfaces through (the five analytic surfaces its instances; closed-form SSI
under N7 kept as the exact path, Newton as the general one), the one-CDT-per-
face Stage 1 built on it, and a first non-analytic instance (ruled / B-spline,
P&T Ch. 10) carried end to end. **State: OPEN** (was DELEGATED; the user has
now decided it, so it is no longer a delegation). Matrix rows graded N/A "by
D14" are re-graded as F5 lands; row 3-06 (NURBS faces as input) is MISSING
from today.

**Amendment (2026-11-12, plan revision; no code change).** Reopening D14
also reopens the representation. Rows 4.2-24 (no parameter coordinates are
formed) and 4.3-05 (the optimization is seeded from a 3D vertex) were
recorded as moot "under N7 + D14" while every surface had an implicit form.
A B-spline has none, so those rows are live debt, and the resolution path is
split: roadmap **F5a** (ahead of F2) builds the surface interface — including
the control-net distance and normal-cone bounds of Theorems A and 4.1, which
pointwise evaluation cannot give — and carries (u, v) per vertex per face
through Stages 1–5, result-neutral; roadmap **F5b** builds the one CDT per
face and the first non-analytic instance. N7's closed-form SSI stays as the
exact path where a solver exists.

**Progress (2026-11-16, F5a increment 1; spec
`specs/yang_f5a_surface_interface.md`).** `crates/yang-rs/src/param_surface/`
holds the interface, UNWIRED: the `ParamSurface` trait (domain with
periodicity and degenerate iso-lines, evaluation, first and second
derivatives, the outward normal s_u × s_v, rational Bézier patches over a
parameter rectangle), the five analytic surfaces as its instances on
`stage4_dt`'s pinned embedding, and two generic bounds over the patches —
`control_net_distance` (d(T), §4.1.2 Fig. 6, Theorem A.1) and `normal_cone`
(Theorem 4.1 / Appendix B, the derivative cones from the control-point
differences, a rectangle that fails the hypothesis quartered as the paper
refines). Pins: evaluation and d(T) equal `stage4_dt` bit for bit on 2,000
seeded samples per surface; the cone contains every normal sampled on a
25 × 25 grid over 150 seeded rectangles per surface and over a full turn of
each; it is exactly ±π/4 on a quarter cylinder; it refuses rather than
guesses when the hypothesis never holds. Nothing in the production path
calls it, so the corpus is untouched. **Increment 2 (2026-11-16):**
`stage4_dt::eval_uv` and `d_of_t` are now the interface (`ParamSurface::eval`
and `control_net_distance`, refusals named in `DtError`), their duplicated
nets deleted; every Stage-4/5 d(T) reader reaches the surface through it.
The bit-for-bit pins became independent oracles (the embedding table written
out; d(T) above every densely sampled surface-to-triangle distance), and the
closed-form Gauss maps (N91/N92) are pinned against the net cone: both hold
every normal sampled over the same rectangles. A torus tube-angle span past
2π stays legal, as `tests/n2_dt_adversary.rs` holds. Corpus geometry hash
identical on all 374 cases against a control run (360C / 0W). Next: (u, v)
carried per vertex (increment 3). **State: OPEN.**

**Code location:** [historical — `crates/kernel/` was DELETED 2026-06-11 (Phase 6); the live analog is the five-variant `Surface` enum, `crates/yang-rs/src/geom.rs:37` and `crates/kernel-v2/src/arena.rs:245`] `crates/kernel/src/geometry/surface.rs:56-62`, `crates/kernel/src/tessellation/analytic.rs` (entire file).

**Paper section:** Yang §4.1 + §4.1.1 NURBS-to-Bézier conversion (`yang2025:330-395`).

**Paper requirement:** Yang's whole pipeline takes NURBS B-Rep input, converts to rational Bézier sub-patches, and discretizes via recursive Bézier subdivision. Theorems A.1 and A.2 give the control-net distance bounds that make this work.

**Current implementation:** Five analytic surface types only (Planar, Cylindrical, Conical, Spherical, Toroidal). No NURBS, no Bézier subdivision. The tessellation strategy is geometry-specific dispatch per primitive type, not the unified Bézier algorithm Yang specifies.

**Deviation magnitude:** Scope. We are building Yang for analytic-primitive inputs only. The paper's algorithm scales to NURBS; our subset doesn't need to (yet) but should be acknowledged.

**Notes:** This is the largest scope gap, but the most defensible — analytic surfaces are a strict subset of NURBS, so an analytic-only kernel can be a faithful Yang implementation for that subset. The decision is whether to broaden scope to NURBS later (likely yes for real CAD use) or stay analytic-only.

---

---

## RESOLVED deviations (implementation brought into line with the paper)

### N63 — Stage-4 torus relocation STOPped on an operand's OWN tangent rim (found and fixed 2026-09-21, B2 pipe checkpoint 1)

**Paper:** §4.3 (`refs/text/yang2025_hybrid_boolean.txt:520-540`) — the
optimization targets "the intersection points of the meshes"; §4.4.2
(`:574-583`) — output patches are bounded by "either the original boundary
curves or the intersection curves", the original ones restored as they are.

**Implementation (before):** the KV6d Tier-B torus arm in
`stage4_correct.rs` aggregates its relocation set from `inc0` — EVERY
patch-boundary edge bearing a torus — which includes an operand's own
cylinder↔torus and torus↔torus rims. On a G1 rim (a pipe bend joining its
straight, spec `b2_pipe_sweep.md`) the two surfaces are TANGENT, so the
implicit-pair Newton's rank gate fires by construction and every such
operand STOPped `LocalRefinementRequired` — for a vertex that lies on the
shared rim circle exactly and was never an intersection point.

**Fix:** at a vertex that is NOT on the intersection curve (no `inc0` edge
spanning both operands) the arm measures the pair's tangency at the vertex
and skips a tangent pair. Transversal operand-own vertices are STILL
projected, deliberately: a blanket "intersection vertices only" filter was
measured to regress R0026 CORRECT→ERROR (`VertexOffSurface`) — Stage-1
samples of a rim recovered from a previous boolean's chords sit off the
exact torus by more than the on-surface band, and the old arm's projection
was silently correcting them. That is a separate §4.4.2 restoration gap
(the recovered rim circle is a chord fit, not the exact torus∩plane
section), left as it is and now documented. Byte-identical everywhere the
old arm converged.

**State:** RESOLVED (2026-09-21, B2 pipe checkpoint 1; oracles
`crates/kernel-v2/tests/b2_pipe.rs` — handlebar / S-bend / hollow / chained
cuts re-enter yang; full release assay 291C→292C re-verified after the
R0026 refinement, recorded in the session memory).

### N60 — §4.4.2 output boundary-curve restoration partial: carried same-input curves emitted as mesh polylines

**State:** RESOLVED (2026-08-26, the §4.4.2 flip commit; P5 convention —
mutation-tested red/green oracles, full assay 0 WRONG, no CORRECT
regressions). The restoration is ALWAYS-ON (`YANG_434_OUT=0|off` is the
dev off-knob; `census` stays read-only). Both flip blockers were fixed
structurally the same day (spec inc-4/inc-5): R0054 by kernel-v2
conformal grid-aligned arc sampling (global azimuth grid + conforming
vertex inserts, band-free, always-on); F0085 by aligning
`validate_planar_face`'s loop-vertex planarity check with its DOCUMENTED
debug-only tier (the F1 TAU_EVAL gate is the production contract; the
strict 1e-12 tier fired in release on a chained-re-entry precision
ratchet at a triple-plane corner). A third latent unmasked by the flip
(kernel-v2 barrel-arm hole windowing — a hole left at a ±span image of
its in-ring position is outside the outer polygon and its corridor is
silently FILLED; spec inc-7) was fixed always-on the same day. Flip
corpus: **271C/0W/36E/1EE/0T** (+R0020, +R0095, +C0105 — the
hole-window latent was C0105's selfx root; seven explained detail
shifts, zero CORRECT regressions). RESIDUAL (no standing divergence measured): only `Circle`
carried curves are restored — the inc-0/inc-1 censuses found zero
non-circle carried-edge customers corpus-wide; the restore pass counts
every decline (`[s434-restore]` stats). A non-circle customer, if one
ever appears, enters the ledger as its own new entry. NEW capability gap
recorded (not a deviation): the M8 n-ary mixed-arc vocabulary declines
seam-split (4-arc) strip laterals — zero corpus customers, named by the
quarantined `nary_tessellated_group_stage0_meshes` fixture (spec inc-6).

**Code location:** `crates/yang-rs/src/stage5_output_refine.rs`
(`restore_carried_edge_curves`, wired in `stage5_topology::emit_topology`
immediately before the I5-1b seam chain-merge).

**Paper section:** §4.4.2 (`refs/text/yang2025_hybrid_boolean.txt:592-605`)
— the B-Rep Boolean output restores patches bounded by "either the original
boundary curves or the intersection curves".

**Current (default) behavior:** the emission types cross-input intersection
seams via `intersection_curves` but leaves ORIGINAL boundary curves between
same-input output faces as one `LineSegment` edge per mesh seam segment — a
polyline at Stage-1 mesh density. Corpus-wide consumer census
(`KV2_CHORD_DEPTH_CENSUS`, 2026-08-24): 372 developable-patch faces in 40
cases carry boundary chords deeper than their own render facet band (to
78×; 29 of the cases SUPPORTED_CORRECT — silent render sag); the KV9-F2a
folds (R0003/R0100/R0020) are this depth meeting a CDT sliver. Producer
census (`YANG_434_OUT=census`): 15 077/15 077 deep chords matched an INPUT
`Circle` edge at ≤1.0e-11 (revolve rim circles).

**Gated behavior:** eligible chords (2 loop uses / 2 faces / same input /
different input faces; both endpoints on exactly ONE candidate input circle
within `TAU_EVAL·(1+max(r,coord))`; sweep ≤ π/2; minor-arc midpoint ON BOTH
owner surfaces) are re-typed onto the input circle; the always-on I5-1b
merge coalesces the runs; kernel-v2 samples at render density. Gated corpus
(after the two 2026-08-25 follow-up fixes: the merge open-run loop floor,
always-on; the midpoint domain certification): R0020 + R0095
ERROR→SUPPORTED_CORRECT; R0003/R0100 advance from their folds to the
pre-existing ring-CDT family; six initial regressions reduced to TWO:

- **R0054** — render-density conformality: a sliver between two adjacent
  `ArcSample`s (sagitta 0.052) and a boundary vertex 0.0089 away in-chart
  folds at dot −0.1042; the old mesh polyline was conformal through
  near-rim vertices by construction. Fix: boundary-aware/conformal arc
  sampling in the kernel-v2 patch tessellator (P10: not a margin band).
- **F0085** — NonPlanarFace(35097) deep in the 20-op chain; unanchored.

**Oracles:** 8 unit tests (`tests_unit/s434_output_restore.rs` ×7 incl.
decline-identity and the R0063 chord-of-rim red pin;
`stage5_seam_merge::open_run_keeps_loop_at_three_edges`). Pre-fix default
corpus BIT-IDENTICAL (267C/0W/40E/1EE/0T); the always-on merge loop floor
then converts R0009 in default mode as its exactly-one delta (its
material-CCW cylinder-loop error was the conic merge's own under-3
coalescing) → canonical 268C/0W/39E/1EE/0T.

**Remediation:** anchor + fix the two blockers, then flip
(`YANG_434_OUT=0|off` becomes the dev off-knob) and rebaseline.

**Amendment (2026-10-30, the three on-surface WRONG rows R0015 / R0026 /
R0050 — ledger N100 item 3's measured cases).** The pass types every output
chord between two DIFFERENT surfaces, one of them curved, not only carried
same-input ones. §4.4.2's output boundaries are "either the original
boundary curves or the intersection curves" (`:589-592`); a chord between
faces on S0 and S1 lies on S0 ∩ S1 whatever its provenance. Three changes,
each certification-driven (P10), each leaving every chord the pass typed
before byte-identical:
1. **Surface-pair candidates.** When no carried input curve is in band
   (or the chord is cross-input), the candidates are `ssi_rs::intersect` of
   the two owner surfaces — the curves Stage 3 types A×B edges with — under
   the same endpoint band, sweep and midpoint-on-both-surfaces rules. A
   `Line` candidate leaves the chord a `LineSegment`. It reaches the two
   Stage-3 gaps of N104 after Stage 4, so the torus block and the conic
   maps never see the type.
2. **Candidate identity within the band.** Copies of one rim's descriptor on
   its two input faces are one candidate (`same_curve_within`: centre,
   plane, axis and radii within the band; a surface pair keeps bit
   identity — no near-twin measured). R0015's cylinder rim carried two
   circles with centres one ULP apart, so every chord of it was declined
   as ambiguous.
3. **Pair chord certificate by bisection.** The surface-pair arm demanded
   the chord's OWN sag be within the Stage-1 chain bound — a demand on mesh
   density, not on the curve. It now certifies the chord the way Stage 1
   certifies a carried pair edge of any length (`pair_chord_certified`:
   recursive midpoint Newton projection onto both surfaces, foot strictly
   inside, sag below the chord, down to the chain bound, depth 12 — the
   same recursion and cap kernel-v2's render sampler applies, so a
   certified chord is one the import samples along the same arc). R0026's
   three Stage-0 overlay chords (2.0–2.7× the bound) were declined and
   shipped straight, 1.9e-4 m off the torus.

Pins: `tests_unit/s434_output_restore.rs` — `cross_input_chord_typed_from_its_surfaces`,
`cross_input_chord_between_planes_not_eligible`,
`perpendicular_torus_plane_section_typed_as_its_circle`,
`copies_of_one_circle_one_ulp_apart_are_one_candidate`,
`wide_pair_chord_certified_by_bisection_is_typed` (was
`wide_pair_chord_past_the_chain_bound_declined`, the retired rule),
`pair_chord_spanning_two_branches_not_certified`; the three off-curve pins
now assert the chord is never typed onto the wrong carried curve and is
typed from its surfaces instead; `same_input_face_pair_not_eligible` gives
its two owners the one surface a single input face has. Verdict:
**faithful generalization** (§4.4.2). Corpus (release, 12 jobs, 900 s, wall 491 s): **360C / 0W / 9E / 5EE / 0T** over 374 — exactly R0015, R0026, R0050 WRONG → CORRECT, every other verdict held, worst on-surface reading 3.5e-10 of scale (unchanged).


### N6 — §4.5.4 illegal self-intersection detection/removal absent

**State:** RESOLVED — **closed as detection-shipped by user ratification
2026-07-17** ("close N6 as detection-shipped, removal tracked under N2").
Detection SHIPPED 2026-07-17 (task #173 increment 1, commit aacc17aa); the
removal half (§4.5.4 "perform local refinement") is tracked under **N2** as
part of the #169 mesh-update loop — the `YANG_SELFX_PROBE` fire-list (53
cases) is that increment's ready-made worklist.

**Code location (detection, two layers — spec
`specs/yang_173_selfx_detector.md`):**
- PRODUCTION loud STOP: kernel-v2
  `validate::selfx::validate_boolean_output_self_intersection`, called at
  the boolean assembly boundary (`boolean/mod.rs`, beside the F1 planarity
  gate). Render-resolution port of the corpus-calibrated assay oracle
  (`check_no_self_intersection`, PR-TH1 + PR-KV11 semantics); typed
  `KernelV2Error::SelfIntersectingBooleanOutput`.
- Diagnostic (banked): yang-rs `YANG_SELFX_PROBE` — exact non-adjacent
  tri–tri (`cherchi_rs::detect_improper_contacts`) on the final Stage-4/5
  mesh, before `emit_topology`. Byte-identical off.

**Paper section:** §4.5.4 (752-758).

**Measured reality (2026-07-17 sweep, spec §6):** the two layers see
DISJOINT classes. The exact Stage-4 test fires on 53 cases (33 CORRECT) —
relocation-minted seam chord-crossings, the paper's "new intersections
during mesh updating", whose remedy is REMOVAL (#169 increment 2), not a
STOP (wiring it as a STOP was P10-refuted). The C0116/C0105 silent-wrong
class (B-Rep-level trimmed-surface penetration, sub-sagitta at Stage-4
resolution) is only observable at render resolution — the shipped gate
converts both to loud typed STOPs (assay 248C/4W → 248C/2W).

**Sign-off:** *signed off* — user ratification 2026-07-17, closure as
detection-shipped; removal responsibility transferred to N2/#169.

#### D2 — Extra post-tessellation repair pipeline (legacy S-H residue) — REMOVED

**State:** RESOLVED (REMOVED 2026-05-18) — legacy post-tessellation repair pipeline deleted; successor structural items were re-recorded as N-entries.

**Status:** REMOVED 2026-05-18. Replaced with Yang-compliant "no post-processing" path. Some new structural-deviation work surfaced; tracked below.

**Original code location:** `crates/kernel/src/tessellation/repair.rs` (entire module, ~4075 LOC; including extensive probe scaffolding from PR-Y40/Y45). Called from `crates/kernel/src/tessellation/mod.rs` lines ~568-792 (main `tessellate_solid_ext` cleanup loop) and ~5220-5322 (`tessellate_solid_bounded` stage-f F.0-F.4 sub-passes).

**Paper section:** Yang §4.4.3 (`yang2025:599-605`).

**Paper requirement:** "The watertightness of our result is **inherited from the mesh Boolean output**, ensuring the mesh has no geometric gaps." Yang asserts watertight-by-construction with no post-processing.

**Removal (2026-05-18):** Deleted `repair.rs` entirely. Removed `mod repair;` and `use self::repair::*;` from `tessellation/mod.rs`. Stripped all in-pipeline call sites at the two locations above. Deleted 3 test clusters (~270 LOC of tests targeting the deleted functions: `dedup_*`, `cross_face_nm_*`, `test_steiner_fan_*`). Extracted `count_unpaired_in_mesh` into a new `tessellation/diagnostics.rs` (~55 LOC) since it's pure measurement, not repair. The `weld_shared_edge_vertices` + `compact_unreferenced_vertices` helpers in `mod.rs` remain (fan-path-specific, separate deviation — see D5).

**Empirical impact (honest numbers, no repair masking):**

| Gate | Before D2 | After D2 | Delta |
|---|---|---|---|
| F0020 unpaired | 35 | **54** | +19 (was masked) |
| F0020 degenerate tris | 2 | 24 | +22 (was being removed) |
| F0020 non-manifold edges | 2 | 14 | +12 (was masked) |
| F0020 triangle count | 124 | 154 | +30 (no dedup/welding now) |
| kernel lib | 1268/24/42 | 1249/34/42 | -19 pass / +10 fail (9 tests removed; 10 newly exposed failures) |
| yang_fast | 13/157 | 13/157 | unchanged |
| pr_y31_f0044_extras_zero | GREEN | GREEN | unchanged |

The yang_fast pass rate didn't drop — confirming the repair pipeline was never closing corpus cases, just dressing F0020's diagnostic numbers.

**Significance:** F0020's "35 unpaired" figure that the prior 17 PR cycles chased was partly a repair-pipeline artifact. The real defect count is 54. The other 19 were closed by post-hoc welding/filling/T-junction-splitting that Yang doesn't have. Future work is against the honest 54 baseline.

**Banked findings exposed by D2 removal (each a candidate for its own deviation entry if substantive):**
- 24 degenerate triangles (zero-area or near-zero) survive in F0020 output. Upstream is producing these; Yang's algorithm should not.
- 14 non-manifold edges (count ≠ 2). Yang's bijective mesh-boolean output should be 2-manifold.
- 5 reversed normals. Yang's bijective mapping preserves orientation.
- 30 extra triangles vs the prior dedup'd output. Some are duplicates from upstream; some are genuine missing-then-now-emitted.

These are real upstream defects the repair was hiding. Investigating them is the natural next step — and now it's possible because we're not measuring against a masked baseline.

**Sign-off:** *resolved* per the directive that D2 must be removed.

### N1 — Stage-2 labels taken from the C++ sidecar, not a native arrangement

**State:** RESOLVED — native `cherchi-rs` arrangement replaced the sidecar (M6/M7 complete); the signed-off interim no longer exists. Original user sign-off 2026-05-28 retained below.

**Code location:** `crates/cherchi-sidecar-rs/` (interim `LabeledArrangement`
producer) consumed by `crates/yang-rs/` Stages 5/6.

**Paper section:** §4.2 (mesh boolean) → the per-output-triangle origin +
patch in/out labels that §4.4.2 reassembly consumes are, in the paper, products
of the implementation's *own* exact mesh arrangement.

**Current behavior (interim):** `yang-rs` obtains the `LabeledArrangement` from a
patched Cherchi 2022 `mesh_booleans` binary (subprocess), not from a native
pure-Rust arrangement. This is the deliberate decoupling that lets functional
Yang (mesh-approximate) exist before the native arrangement is written.

**Architectural consequence:** the boolean pipeline depends on an external C++
binary and is **not WASM-compatible** while this path is active. Also bounded by
Cherchi's input axioms (manifold/watertight/intersection-free), enforced at
roadmap M1.

**Remediation:** roadmap **M6** replaces the producer with the native
`cherchi-rs` Stage-2 arrangement behind the *same* `LabeledArrangement`
interface (sidecar retained as differential-parity oracle); **M7** clean-rooms
the indirect predicates from Attene's paper and restores WASM.

**Sign-off:** approved by Sequoia Alexander, 2026-05-28, rationale: deliberate
strategy — decouple "functional Yang" from "native arrangement complete";
WASM-break during the development phase is accepted (no users; personal
experiment). Tracking: `docs/yang_functional_roadmap.md` M6/M7.

### N3 — §4.5.3 collinear/degenerate-tangent treated as healthy (logic inversion)

**State:** RESOLVED (2026-06-01) — `is_reversed` returns `true` on degenerate t̃; logic inversion fixed. See in-entry RESOLVED note.

**Code location:** `crates/yang-rs/src/lib.rs:2504-2506` — returns `false` (no
reversal) when `t_tilde_len < TAU_WORK`, commented "Degenerate/collinear t̃ ⇒
healthy, no reversal."

**Paper section:** §4.5.3 (refs/text/yang2025_hybrid_boolean.txt:743-745) — places
collinear triples **within** the reversal subset: "if … collinear, t̃ is almost
degenerate … we directly detect the reversal, avoiding the angle comparisons."

**Current behavior:** inverts the paper — collinearity ⇒ *healthy* and the check
is skipped. Harmless on circle/ellipse edges (no 3 collinear points), **but
reachable on Line-type intersection edges** (axis-parallel `plane∩cylinder` →
lines), which `cylinder ∪ box` can produce. The only finding where the code
actively *contradicts* the paper rather than deferring.

**Severity:** medium (latent — reachable via line edges; not exercised by the
current circle/ellipse canonical tests).

**Remediation:** implement the paper's branch (on collinear consecutive points,
detect reversal directly).

**RESOLVED (2026-06-01):** `is_reversed` now returns `true` on degenerate t̃
(`|t̃| < TAU_WORK` ⟺ `v1 ≈ −v2` ⟺ a U-turn at `p_r`), matching §4.5.3's
direct-detection of the collinear reversal case. Regression test
`tests::n3_degenerate_tangent_is_reversal`; full yang-rs suite unregressed (the
fix does not over-trigger on healthy circle/ellipse edges, where `|t̃| ≈ 2`).
No longer a deviation. **Sign-off:** resolved.

### N4 — Face provenance via centroid-proximity, not §4.2.3 barycentric implicit mapping

**State:** RESOLVED (2026-07-07, task #53) — per-triangle provenance is the sole production path; geometric attribution survives only for the documented lineage-less contract (dev sidecar oracle / `from_mesh`).

**Amendment (2026-10-17, compliance matrix L-4, row 3-07).** RESOLVED covers
face IDENTITY only. The §4.2.3 half — approximate parameter coordinates on
every intersection vertex, the initial values of §4.3's Newton
(`refs/text/yang2025_hybrid_boolean.txt:510-520`, `:539-541`) — was not
built: intersection vertices are tagged `TessellationSource::Intersection`
and carry no (u,v) (`brep.rs:287`), and the pair Newton is seeded at the
arrangement vertex's 3D position (matrix 4.3-05). Under N7 (closed-form
exact SSI on implicit analytic surfaces) nothing is seeded in parameter
space, so the absence is part of N7's substitution and is recorded there.

**Code location:** `crates/yang-rs/src/lib.rs` (~1794-1798) — pick the unique
labeled-solid face plane within `TAU_WORK` of the kept triangle's centroid.

**Paper section:** §4.2.3 — map each intersection point to both surfaces via
Cherchi implicit-point **barycentric** coordinates from the intersecting
triangles.

**Current behavior:** geometric centroid-in-plane proximity, not the
arrangement's intrinsic per-triangle provenance. Works for the current scope; it
is the proximate cause of the **F2** multi-solid `FaceResolutionFailed`. Forced
by **N1** (the sidecar's `LabeledArrangement` exposes only *solid*-level
provenance, not per-triangle barycentric data).

**Remediation:** tied to roadmap **M6** (native arrangement exposes triangle-level
provenance). **Progress (2026-07-01):** provenance attribution is now the PRIMARY
Stage-6 path (geometric is the fallback), fed by a per-triangle → face map
(`tri_face`) emitted by every Stage-0 producer: the inputs' own Stage-1
tessellation (1b), the planar coplanar overlay (2a), and — as of
commit for `specs/n4_coincident_cylinder_provenance.md` — the coincident-cylinder
membrane path (band-strip triangles attributed by azimuth to their arc-patch
face; `u32::MAX` sentinel → geometric fallback where a column has no covering
arc). Geometric attribution remains only for lineage-less / sidecar-backend
inputs; it can be RETIRED once those are the sole remaining consumers.
**RETIRED (2026-07-07, task #53, spec `specs/n4_retire_stage6_fallback.md`):**
the `YANG_N4_FALLBACK_PROBE` measurement proved ZERO fallback hits across the
full corpus on the native backend. A provenance MISS on a lineage-carrying
input (NoSourceEntry / too-short map / `u32::MAX` sentinel) is now a LOUD
`FaceResolutionFailed` — never a silent geometric guess. The geometric path
survives solely for LINEAGE-LESS attribution (documented contract): an
arrangement without `source` (the dev-only C++ sidecar oracle,
`tests/backend_parity.rs`; the in-crate mock-label fixtures) or an input
without a `tri_face` map (a yang boolean OUTPUT chained directly back in —
the yr27/F0066 pattern — or a `from_mesh` B-Rep).
**Sign-off:** resolved (provenance is the sole production path; geometric =
oracle/lineage-less contract only).

### N8 — Stage 0 (§4.5.5 coplanar) verified NATIVE-need, not sidecar-delegated

**State:** RESOLVED (2026-06-02) — verification note: coplanarity is NOT silently sidecar-resolved; confirmed genuine native Stage-0 need. The capability itself landed as N25/M8; residue tracked in roadmap M8 (task #130).

**Audit follow-up (resolved 2026-06-02).** The Yang-conformance audit flagged that
"Stage 0" was conflated between *unimplemented* and *delegated to the sidecar's
arrangement* — unverified. **Verified:** the patched `mesh_booleans` sidecar
emits **multi-solid-labeled** triangles (`surface.len() == 2`) on coplanar-overlap
input (confirmed by `cherchi-sidecar-rs` test
`c3_coplanar_face_yields_multi_attribution`, run against the live binary). Those
multi-attributed triangles flow into `yang-rs`, where the centroid-proximity face
resolution (N4) cannot pick a single source face → loud `FaceResolutionFailed`
(F2). **Conclusion:** coplanarity is NOT silently resolved by the sidecar; it
surfaces as a multi-attributed arrangement. Therefore M8 "Stage 0" is a **genuine
native pre-pass need** (2D coplanar Boolean before discretization, §4.5.5), not
something delegated away. The current loud-F2 deferral is correct. **Sign-off:**
remediation tracked (roadmap M8).

---

## HISTORICAL — legacy `crates/kernel/` audit archive (D-series)

The 2026-05-18 audit findings (three parallel Explore agents, Yang §4.1–§4.5 vs the legacy kernel). The legacy kernel was DELETED at the Phase-6 migration (2026-06-11); code locations in these entries no longer exist. Each entry's State line records its live kernel-v2 analog, if any. Original severity grouping: D2 fundamental (moved to RESOLVED above); D4–D9 structural; D12 performance; D13–D14 scope (D14 moved to PERMANENT batch C above).

### D1 — Simplified earcut used where Yang §4.4.1 specifies CDT

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: cross-face CDT consistency is subsumed by N2 (§4.4.1 mesh-updating, epic #169).

**Status:** OPEN. NOT signed off.

**Discovered:** 2026-05-16 during PR-Y46 architectural review.

**Code location:**
- `crates/kernel/src/tessellation/mod.rs:3471` — `earcutr::earcut(...)` call (convex path)
- `crates/kernel/src/tessellation/mod.rs:3509` — `earcutr::earcut(...)` call (with-holes path)
- `tessellate_planar_face_bounded` in `tessellation/mod.rs` (per-face independent triangulation entry point)

**Paper prescription:** Yang 2025 §4.4.1 ("Mesh updating") at `refs/text/yang2025_hybrid_boolean.txt:548-590`. Quote: "through CDT we obtain valid discretizations of the trimmed meshes" (line ~557). Yang specifies **Constrained Delaunay Triangulation** — an algorithm that enforces intersection-curve polyline boundaries as hard constraint edges across all faces that meet at a shared boundary.

**Current implementation:** uses the `earcutr` crate (Livesu et al. 2021 "Deterministic Linear Time Constrained Triangulation Using Simplified Earcut"). The simplified earcut is a deterministic O(n) ear-removal algorithm. It does NOT enforce constrained edges across face boundaries; each B-Rep face's earcut runs independently with no cross-face coordination beyond shared `disc.positions` vertex pool.

**Architectural consequence:** when two adjacent B-Rep faces meet at a shared boundary that includes intersection-curve vertices, both faces' earcut calls receive the same boundary vertex positions (via shared `disc.positions`), but each face's earcut chooses diagonals independently. This produces the "Case D" defect signature measured across PR-Y43-Y46: all 3 vertex positions are present in the final Render LOD vertex set (sub-class (a) `m1x=3, m5x=3`), but no triangle connects them because each face's independent earcut emitted incompatible diagonals.

**Investigation cost prior to discovery:** 15 PR cycles (PR-Y32 through PR-Y46), ~2821 LOC of probe scaffolding, 0 production code, F0020 unpaired count unchanged at 40 across the entire arc.

**Remediation options:**
1. Constrained earcut wrapper (~80-150 LOC) — detect B-Rep shared edges, pass as hard constraints to earcut OR post-process diagonal flips. Closest to current architecture.
2. Replace `earcutr` with a true CDT (full Bowyer-Watson + constraint enforcement, or port from CGAL / use a Rust CDT crate). ~800-1500 LOC. Highest paper-alignment.
3. Cross-face coordination phase before per-face earcut. ~50-100 LOC for boundary alignment but doesn't fix earcut divergence root.

**Investigation status:** **REMEDIATION IN PROGRESS.** Earcut sweep complete; Tier 2/3 remain.

**Cycle 1 (2026-05-16):** Replaced `earcutr` with `spade::ConstrainedDelaunayTriangulation::try_bulk_load_cdt` at `tessellate_planar_face_bounded` (two call sites: planar-no-holes, planar-with-holes). Constraint edges constructed from boundary loops. Results: F0020 unpaired 40→35; kernel lib 1262→1266; yang_fast 10/157→13/157.

**Cycle 1.1 (2026-05-16):** Removed the earcut-fallback arm at both call sites — `try_bulk_load_cdt`'s silent-conflict callback handles upstream defects internally, so the fallback was unreachable on F0020. Replaced fallback with eprintln + empty output.

**Cycle 1.2 (2026-05-16):** Swept the 9 remaining earcut call sites across the kernel — each replaced with `cdt::cdt_triangulate_flat` (earcut-shaped flat-API wrapper). Sites converted: `boolean/coplanar_preprocess.rs::triangulate_polygon_with_holes` (Yang §4.5.5 path), plus 8 sites in `tessellation/mod.rs` (convex/non-convex polygon, revolve caps, cylinder strip, sphere/torus cap). Removed `earcutr` from `Cargo.toml`. Results: kernel lib 1266→1268; yang_fast 13/157 (unchanged); F0020 35 unpaired (unchanged); cdt unit tests 4→6 passing.

**Earcut now removed from the kernel.** Confirmed via `grep -rn earcutr crates/kernel/src/` returning zero hits.

**Cycle 2a (2026-05-16):** Plumbed `edge_is_intersection` from `ResultTopology` through `WaffleSolid` to a thread-local at tessellation entry. Added `Y47T2_INTERSECTION_PROBE` env-gated probe at `tessellate_solid_bounded` that walks each face's boundary loops and counts which segments map to intersection-flagged arena edges. Default-off byte-identical (F0020 35 unpaired unchanged); kernel lib 1266→1268.

**MEASUREMENT (load-bearing):** On F0020 with probe enabled, the thread-local marker carries 48 arena edges of which 20 are flagged `is_intersection=true`. The first version of the probe used vertex-index inversion via `disc.edge_verts` and reported `intersection_segs=0` across all faces — **that probe had a bug**: vertex inversion is ambiguous because a single vertex belongs to multiple edges. The corrected probe walks half-edges directly (`arena.half_edges[he].edge`) and gives the exact `EdgeIdx` per boundary segment.

**Corrected measurement:** all 20 flagged edges DO appear on boundary loops, totaling 40 face-loop incidences across 7 faces:
- Face4, Face7, Face13: walked_edges=10, walked_intersection=10 — **entirely intersection-bordered** (these are trim faces born from the boolean)
- Face9, Face10, Face11, Face12: walked_edges=5-6, walked_intersection=2-3 — partial intersection borders

**The boundary loops already include the intersection edges, and the CDT calls already pass every boundary segment as a constraint edge** (via the `loops` parameter to `cdt_triangulate_2d_with_loops`). So "Tier 2 = add intersection-curve constraints" produces no new constraints — they're already there.

**Tier 2 EMPIRICALLY REFUTED, with corrected reasoning.** The intersection edges aren't a missing-constraint problem; the boundary IS the intersection in these cases. The Case D 24/24 defect must come from CDT divergence on the SAME boundary input across adjacent faces. Cross-face shared-edge analysis from the deep probe:
- Face4 ↔ Face13: share 10 intersection edges (one large intersection patch boundary).
- Face7 ↔ Face9, Face10, Face11, Face12: share intersection edges across 4 neighboring faces.

The 24 Case D missing triangles are presumably the ones spade chose differently on each side of these shared boundaries.

**Remaining work to close D1 (revised after cycle 2a corrected measurement):**
- **Tier 3:** canonical cross-face Newell basis — eliminate ±ε 2D-projection drift between adjacent faces sharing intersection-edge boundaries (Face4 ↔ Face13 and Face7 ↔ {Face9,10,11,12} on F0020). With identical 2D inputs, deterministic CDT would produce identical outputs on shared regions. Estimated load-bearing.
- **Cross-face vertex-set divergence:** adjacent faces' CDT calls operate on different non-shared vertex sets (each face has its own interior vertices). Even with identical boundary constraints and identical Newell bases, Delaunay diagonal choice on shared-boundary triangles depends on the full vertex set. Forces investigation of global-coplanar-CDT (architectural rewrite Candidate C from the earlier review). The Face4/Face13 case is concrete: both faces' CDT calls see different non-shared vertex sets but identical 10-edge intersection boundary, and presumably emit different diagonals on the shared region.
- **Spade-CDT determinism caveat:** verify that spade actually emits identical triangulations given identical input (vertices + constraints) across separate calls. If spade's `bulk_load_cdt` has any input-order dependence we don't control, that's a contributing factor.

**Implementation choice note:** Yang §4.4.1 says "CDT in CGAL [2024]." We use `spade` (Rust-native CDT, ~5-10k LOC) rather than porting CGAL's CDT (~12k lines of C++ templates plus kernel/predicate infrastructure). `spade` implements the same algorithm class (Constrained Delaunay Triangulation with adaptive predicates via the `robust` crate); the deviation is "CGAL specifically" not "CDT semantics." This is a documented choice, not a behavioral deviation.

**Sign-off:** *not eligible.* Deviation remains until Tier 2 (and possibly Tier 3) lands.

---

#### D3 — §4.5.4 illegal-intersection detection/removal absent

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: N6 (§4.5.4 detection/removal, re-recorded for the new crates).

**Status:** OPEN. NOT signed off.

**Code location:** Not present.

**Paper section:** Yang §4.5.4 (`yang2025:752-758`).

**Paper requirement:** "We detect these illegal intersections [self-intersections in the trimmed mesh arising from discretization or mesh updating] and perform local refinement. Since the input B-Rep model has no self-intersections, these illegal intersections are eliminated."

**Current implementation:** No detection or removal logic for post-trim self-intersections. The `no_self_intersection` oracle counts them as a test gate but doesn't fix them.

**Deviation magnitude:** Fundamental. An entire §4.5.4 step is missing.

#### D4 — §4.5.2 global re-tessellation instead of localized refinement

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: §4.5.2 localized refinement — N2/#169 Phase C.

**Status:** OPEN. NOT signed off.

**Code location:** `crates/kernel/src/boolean/yang_integration.rs:843-904`.

**Paper section:** Yang §4.5.2 (`yang2025:659-670`).

**Paper requirement:** When optimization fails in a region, refine only the surfaces traversed by the failed intersection curve segment plus a one-ring of neighbors. Re-compute intersections only in the refined regions.

**Current implementation:** When the SSI optimization can't recover, the entire pipeline halves `d_ε` and re-tessellates BOTH solids globally, up to 2 rounds. Not localized.

**Deviation magnitude:** Structural.

#### D5 — §4.4.1 r_A = r_B = r identification — PARTIALLY ADDRESSED via plane-intrinsic origin

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); planar side resolved pre-deletion; curved side subsumed by N2 chart work (`SurfaceChart`).

**Status:** PARTIALLY RESOLVED 2026-05-18. The 3D-vertex side of `r_A = r_B` is already enforced by the shared `disc.positions` pool. The 2D-projection side (which is what CDT actually sees) now uses a plane-intrinsic origin so coplanar adjacent faces produce byte-identical 2D coords for the same 3D point.

**Code location:** `crates/kernel/src/tessellation/mod.rs::tessellate_planar_face_bounded` — now takes a `plane_origin: [f64; 3]` parameter, used everywhere the prior code used `ordered_verts[0]`.

**Paper section:** Yang §4.4.1 (`yang2025:548-556`).

**What was the deviation:** 3D vertex identity was preserved (shared `disc.positions` pool) but the 2D coordinate that CDT received depended on `ordered_verts[0]` — i.e., the FIRST boundary vertex of the face. Two adjacent coplanar faces have different `ordered_verts[0]`, so the same 3D point projected to different 2D coordinates on each side. Deterministic CDT given different inputs is not equivalent to deterministic CDT given the same inputs.

**Fix (2026-05-18):** Pass the plane's intrinsic origin (`plane.origin` from `SurfaceGeom::Planar`) as the 2D origin. Two coplanar faces share `plane.origin` → identical 2D coordinates for shared 3D points.

**Remaining gap:** the fallback path (when surface geometry is unknown) still uses a vertex-derived origin. This is a sub-deviation but the fallback is only hit for faces without surface info, which Yang assumes don't exist.

**Sign-off:** *partially resolved.* Full closure when D14 (NURBS/Bézier support) lands, since each parametric surface will have a canonical origin.

#### D6 — §4.4.1 Fig 11 split/merge/insert procedures unclear

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: N2 (§4.4.1 Fig 11 split/merge/insert).

**Status:** OPEN. UNCERTAIN.

**Code location:** `crates/kernel/src/boolean/topology_extract.rs:249`, `mesh_arrangement.rs`, `cherchi/fast_trimesh.rs`.

**Paper section:** Yang §4.4.1 Fig 11 (`yang2025:555-565`).

**Paper requirement:** Three preprocessing steps before CDT:
- (a) Locate the constraint edge containing intersection point q; split it at q.
- (b) If a split-edge endpoint p is too close to q, merge p with q.
- (c) If an intersection loop has no interior mesh vertices, insert one.

**Current implementation:** Generic `split_edge` and `insert_vertex_into_triangle` routines exist. Whether they're applied in this exact sequence at CDT-prep time is unclear.

**Deviation magnitude:** Structural pending clarification.

#### D7 — §4.4.2 patch segmentation: flood-fill vs Cherchi 2022 per-patch ray-cast

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); resolved by the rewrite: native `cherchi-rs` implements Cherchi 2022 per-patch ray-cast (M6/M7, sidecar-parity-certified).

**Status:** OPEN. UNCERTAIN.

**Code location:** `crates/kernel/src/boolean/topology_extract.rs:404-637, 1868+` (`face_survival_detect`).

**Paper section:** Yang §4.4.2 (`yang2025:574-598`).

**Paper requirement:** "We directly apply a standard inside/outside classification step [Cherchi et al. 2022]." Cherchi 2022 uses per-patch ray-casting through manifold-edge barriers.

**Current implementation:** Flood-fill patch segmentation with manifold-edge-barrier walking. Comment at `topology_extract.rs:508-514` notes a "refactor from Yang's intersection-edge-barrier flood to Cherchi 2022 §5 manifold-edge-barrier flood" — but whether the refactor matches Cherchi exactly or is a variant is unclear.

**Deviation magnitude:** Structural pending clarification.

#### D8 — §4.5.1 boundary step rescaling via surface-switching

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); no live analog recorded; revisit only if it surfaces empirically in kernel-v2.

**Status:** OPEN. UNCERTAIN.

**Code location:** `crates/kernel/src/boolean/intersection_opt.rs:901-1006`.

**Paper section:** Yang §4.5.1 (`yang2025:626-638`, Fig 12).

**Paper requirement:** When a Newton step exits the current surface's domain, **rescale the step magnitude** to land on the boundary curve `C_b`; continue optimization on the adjacent surface from there.

**Current implementation:** Clamps the parameter update to domain bounds, then if the point exits, finds the adjacent face and switches surface parameterization entirely. Both prevent escaping the domain but the mechanics differ from Yang's step-rescaling.

**Deviation magnitude:** Structural; semantic equivalence uncertain.

#### D9 — §4.1.2 per-surface u-v CDT for adjacency handling — PARTIALLY ADDRESSED

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); planar side resolved pre-deletion; curved side subsumed by N2/`SurfaceChart`.

**Status:** PARTIALLY RESOLVED 2026-05-18. For planar surfaces, the CDT now operates in the surface's intrinsic 2D frame (plane.origin as origin, plane.normal as basis source). This is the §4.1.2 "in its own u-v domain" requirement for planar patches.

**Code location:** `crates/kernel/src/tessellation/mod.rs::tessellate_planar_face_bounded`.

**Paper section:** Yang §4.1.2 (`yang2025:397-410`).

**Original deviation:** "compute the 2D basis from boundary vertex order" — vertex-dependent, drifts across adjacent faces.

**Fix (2026-05-18):** The 2D basis (`u_axis`, `v_axis`) was already derived from `plane.normal` via `compute_plane_basis()`. The 2D origin (changed today) now comes from `plane.origin`. Both are intrinsic to the surface. Adjacent coplanar faces share the entire 2D frame.

**Remaining gap:** Yang §4.1.2 also describes the discretization step (sample u-v rectangle then re-sample boundary curves) as a separate phase from the post-boolean §4.4.1 CDT. We collapse both into a single per-face CDT call. For analytic surfaces other than planes (cylinder, sphere, cone, torus), tessellation is geometry-specific and does NOT use CDT in the surface's parametric (u,v). Closing this requires either (a) running CDT in (θ, z) for cylinders, (u, v) for sphere etc., or (b) accepting per-surface tessellation as adequate when it doesn't share boundaries with other curved surfaces.

**Sign-off:** *partially resolved* for planar surfaces. Curved-surface side remains for future work bundled with D14 (full NURBS handling).

#### D10 — Tessellation density not fully `d_ε`-driven

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: N5 (Stage-1 discretization).

**Status:** OPEN. NOT signed off.

**Code location:** `crates/kernel/src/tessellation/mod.rs:34-87`.

**Paper section:** Yang §4.1 (`yang2025:330-395`).

**Paper requirement:** Discretize each surface with iterative refinement until distance-to-surface < `d_ε`. Adaptive per surface, driven by `d_ε`.

**Current implementation:** Three LOD modes: `Boolean` (fixed 16 segments/circle), `Render` (fixed 64), `Adaptive { d_epsilon }` (sagitta-formula segment count for circular edges only). Production path uses fixed `Boolean` LOD for boolean stages and fixed `Render` LOD for output. Adaptive is invoked but constrained to circular-edge sagitta — not the full surface-iterative refinement Yang prescribes.

**Deviation magnitude:** Structural.

#### D11 — `d_ε` computed from combined-AABB across both solids

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); live analog: N5 (Stage-1 discretization).

**Status:** OPEN. NOT signed off.

**Code location:** `crates/kernel/src/boolean/yang_integration.rs:642-661`.

**Paper section:** Yang §4.1 (`yang2025:378-382`).

**Paper requirement:** "We select `d_ε` as a value 10⁻² · d relative to the diagonal length d of the AABB of **the B-Rep model**" (singular).

**Current implementation:** `d_ε = 0.01 · diag` where diag is the AABB diagonal over BOTH solids' vertices combined. Single `d_ε` value used for both operand discretizations.

**Deviation magnitude:** Structural. May over-smooth small solids when paired with large ones.

#### D12 — O(n²) broad-phase intersection detection vs octree

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11); performance-only; revisit broad-phase in kernel-v2 if profiling demands.

**Status:** OPEN. NOT signed off.

**Code location:** `crates/kernel/src/boolean/cherchi/intersection_class.rs:106-160`.

**Paper section:** Yang §4.2.1 (`yang2025:450-451`).

**Paper requirement:** "We use an **octree** to detect triangles that are closer than `2·d_ε`."

**Current implementation:** O(n²) pairwise loop over all triangle pairs with AABB culling per pair. Comment at line 107 acknowledges this: "Simple O(n²) broad phase with AABB culling + Gauss map filtering. For production, replace with BVH/octree."

**Deviation magnitude:** Structural for scale; functional behavior is correct for small inputs.

#### D13 — Gauss-map check uses triangle-normal dot product, not Theorem 4.1 cones

**State:** HISTORICAL — cites legacy `crates/kernel/` (DELETED 2026-06-11). Closed-form conservative `GaussMap` for all five analytic surfaces landed 2026-10-27 under **N92** (`crates/yang-rs/src/gauss_map.rs`); only the Bézier control-net Theorem 4.1 half remains out of scope with D14/NURBS.

**Status:** OPEN. NOT signed off.

**Code location:** [historical — `crates/kernel/` was DELETED 2026-06-11 (Phase 6); this path no longer exists] `crates/kernel/src/boolean/cherchi/intersection_class.rs:117-149`.

**Paper section:** Yang §4.2.2 Theorem 4.1 (`yang2025:457-480`).

**Paper requirement:** Construct circular cone C₃ around a₃ = (a₁ × a₂) / |a₁ × a₂| where a₁, a₂ are from the Bézier control net. The cone bounds the normal-vector field of the entire patch.

**Current implementation:** Per-triangle normal cross product + dot-product check. Valid for flat triangles; not the cone-construction Theorem 4.1 prescribes.

**Deviation magnitude:** Scope (Bézier-specific algorithm). Becomes a structural deviation when D14 (NURBS support) is closed.

---

### N59 — §4.5.3 reversal sweep covered TYPED chains only; pair-relocated (untyped) chains were never swept

**State:** RESOLVED 2026-08-24 (same-session discovery and fix; spec
`yang_453_pair_chain_reversal.md`; P5 convention — red/green by census-vs-act
on the pin plus the byte-identical off-knob, full assay: 265→267 C, 0 WRONG,
three explained deltas — R0028 + R0025 (both recorded ring-fold cases,
ERROR→SUPPORTED_CORRECT, all oracles) and R0032 (the Stage-6 double-cover
wall peeled; the chain advances to the recognized curved partial-patch
NotSupported boundary — ERROR→UNSUPPORTED(curved-profile))).

- **Code:** `stage4_correct/reversal.rs` `sweep_reversed_intersections`.
- **Paper:** §4.5.3 (`refs/text/yang2025_hybrid_boolean.txt:700-745`) — the
  reversed-intersection correction is stated for the optimized intersection
  polyline generally; Fig. 15's accurate tangent `n_A × n_B` is
  surface-agnostic.
- **Was:** the sweep tested all-conic cycles (angle band), mixed-cycle
  straight runs (`LineSegment`-typed, angle band), and shared-conic sites
  (#145, exact parameter order). Edges relocated by the torus block's
  implicit-pair/triple Newton carry NO `Curve` entry: untyped sites always
  fell into the shared-conic `continue`, and a fully-quartic boundary cycle
  was not even collected (`any_intersection` demanded a typed edge).
- **Consequence:** pair-Newton relocation projects onto the INFINITE pair
  curve; near a junction the nearest point can lie past the domain endpoint
  (R0028: v66/v67 entered Stage 4 at cap −3.6e-5, relocated to +2.0e-4 —
  within the corridor gate), producing an out-of-order tail the un-extended
  sweep never corrected — surfacing three stages later as the recorded
  developable-ring closure fold ("ring rejected by CDT" / torus UV-CDT).
- **Now:** pair sites (both edges untyped, Phase-A incidence dedups to the
  SAME both-input 2-surface pair) are tested by progression sign along
  `n₀ × n₁` (`d1·d2 < 0` — the #145 parameter test's general-surface form;
  the angle band stays out, its coarse-chord false positives being
  P10-disproven), victim = p_r with the tangent-nearer survivor, through the
  existing resolution gate / junction-protected collapse / restart path.
  Junction safety is structural: eligibility makes p_r chain-interior.
  `YANG_453_PAIR`: unset/1 = on, 0/off = off-knob, census = report-only.


## HISTORICAL — investigation journal (diagnoses, refutations, superseded mechanisms)

Work-history records retained for their measurements and lessons. None is a standing divergence. New diagnosis/refutation write-ups should go to session memory or a spec's history section — add a ledger entry only when a standing divergence (OPEN or PERMANENT) is created or changed.

### N48 — Render-collapse twins (R0012/R0098) are GENUINE, sidecar-certified: root-caused to Stage-0 overlay near-coincident sweep-event columns (task #166, DIAGNOSIS)

**State:** HISTORICAL — DIAGNOSIS (task #166). Root-cause analysis retained; the fix path it scoped was refuted by N49/N54, and the twin cases were ultimately recovered compliantly by N56 §4.3 dedup. No standing divergence.

**Status:** ROOT-CAUSED (task #166). Diagnostic tool
`crates/cherchi-rs/tests/twin_diag_r0012.rs`. No production change this
increment — the fix is a scoped Stage-0 near-degeneracy increment (below), and
attempting it as a drive-by is a P9/P10 trap (see "Why not fixed here").

**Symptom.** R0012 (`FaceId(1023)`) and R0098 (`FaceId(599)`) both fail
kernel-v2's G1 render-precision gate: `TessellationFailed { reason: "planar
triangle collapsed at render precision" }`. Each collapsing face carries a
vertex TWIN — two output B-Rep vertices geometrically one point but a few ×1e-7
apart (R0012 d=7.04e-7 @ scale ~70; R0098 d≈4e-6 @ scale ~2200), far below the
model coincidence tolerance `TAU_MODEL·(1+scale)` (~1e-5 / ~2e-4 respectively).

**The open question #166 posed** (from N47): are these twins a NATIVE
`cherchi-rs` arrangement artifact (a duplicated LPI the C++ reference does not
emit — fixable in cherchi-rs) or GENUINE arrangement output (present in the
exact arrangement — the downstream must handle)?

**Answer — GENUINE, reference-certified.** Feeding each case's exact Stage-2
operand meshes (`YANG_STAGE0_DUMP_DIR` dump) through both
`native_labeled_arrangement` and the Cherchi 2022 C++ sidecar
(`cherchi_sidecar_rs::labeled_arrangement`) yields **bit-identical arrangements**:
R0012 → 9160 verts / 25426 tris, 14 sub-1e-4 coincident pairs, min gap 7.038e-7
on BOTH backends (the twin at (43.0266,−55.9136,−71.8299) is present, identical,
in each); R0098 → 3634 verts / 8566 tris, 3 pairs, min gap 2.591e-6 on both.
The native port is NOT the culprit — reference parity holds exactly. (Tool:
`twin_diag_r0012.rs`; both cases run under it.)

**Root cause — Stage-0 §4.5.5 coplanar-overlay sweep-event near-degeneracy.**
The twins already exist in the Stage-0-REWRITTEN operand meshes handed to the
arrangement (the arrangement faithfully carries them). In R0012's overlay dump,
two *genuinely distinct* gear-B corners — `corner_b(1019)` at
(47.548857.., −71.142.., −46.458..) and `corner_b(1022)` at
(47.548856.., −73.612.., −45.404..), ~2.7 apart in 3D — project to sweep-`u`
values only **1.11e-6 apart** (u = p·e₁ = 63.12911013920474 vs
63.12911125207131). The exact plane-sweep (`coplanar_overlay.rs` step 2,
`xs = distinct endpoint x's` over `RBig`) therefore opens TWO event columns
1.11e-6 apart, and lifts the *other* polygon's crossing edges at BOTH columns,
minting pairs of LIFT vertices ~1e-6 apart in 3D along the thin slab between
them. Those near-duplicate lifts are the twins. They survive by design: the
overlay's f64-rounding interner welds only BIT-identical points
(`RoundedTri::CoincidentNeedle`), and `triangulate_ring`'s B6 is explicit that
femto-near-duplicate DISTINCT vertices are "NEVER a tolerance weld." Both
backends reproduce them because the input already contains them.

**Paper basis for the eventual fix (P8).** Yang §4.4.1 / Fig. 11(b)
(`refs/text/yang2025_hybrid_boolean.txt` 535–538): *"we remove a point if it is
too close to another"*, and §4.5.5's requirement that Stage 0 emit IDENTICAL,
coincidence-free meshes for both models. Two exact sweep events within the model
tolerance are ONE event; the robust-sweep fix merges them.

**Why not fixed here (P9/P10).** Merging the two `xs` events is NOT a contained
change: the split sub-segment arrangement `subs` still references the dropped
event x, so the slab filter `s.a.x <= xl && s.b.x >= xr` would silently drop a
sub-segment that ended at the removed event — the whole exact sub-segment
arrangement must be re-snapped, a substantial reformulation touching every M8
coplanar case. The alternative — a post-hoc model-tolerance weld of the Stage-0
output meshes + degenerate-triangle drop — risks fan/non-manifold-edge folds and,
per the R0091 precedent, welding un-relocated arrangement geometry can produce a
GREEN-but-WRONG B-Rep Euler-χ that the internal assay CANNOT catch (sidecar
parity certifies the ARRANGEMENT, not the final yang B-Rep χ). Either path is a
scoped increment with its own spec + red test + full-assay certification, not a
session-end drive-by.

**Scoped fix (next increment).** Robust event-column merge in
`coplanar_overlay::coplanar_overlay_multi` step 1/2: when two exact `xs` events
lie within `TAU_MODEL·(1+scale)`, snap the sub-segment endpoints of the arrangement
so both collapse to one representative column BEFORE `line_pts`/slab
construction — the standard near-degenerate-sweep unification. Guard so it fires
only on genuine sub-tolerance event pairs (a strict no-op for every other
coplanar case ⇒ byte-stable assay outside R0012/R0098). Certify with the full
release assay (0 WRONG, no CORRECT lost) AND the sidecar arrangement parity on
both cases' operand meshes.

**Oracles / verification.** `twin_diag_r0012.rs` (env-gated reference-parity
diagnostic: native vs sidecar arrangement on dumped operand meshes, reports
coincident pairs ± a target). Reproduction recipe in the file header. The
render-collapse itself is pinned by kernel-v2's always-on G1 gate.

**Sign-off:** solo-operator variant (P5); the decisive oracle is
implementation-blind reference parity (native `cherchi-rs` ≡ Cherchi 2022 C++
sidecar, bit-identical on both cases). Diagnosis-only entry per P2 Yang-increment
clarification; the production fix lands as its own certified increment.

---

### N49 — Refutation of N48's scoped fix: input-column snap breaks boundary-shared seams; the event-column merge must be interior-only (task #166)

**State:** HISTORICAL — REFUTATION (task #166, P10). Corrected N48's scoped fix; superseded by N50, then by N53/N56. No standing divergence.

**Status:** DIAGNOSIS REFINED (task #166). N48's *root cause* stands
(sidecar-certified: near-coincident Stage-0 overlay sweep-event columns mint the
R0012/R0098 render-collapse twins). N48's proposed *scoped fix* — snap the exact
sweep-event x's / sub-segment endpoints to one representative column before
`line_pts`/slab construction — is **REFUTED** here by a concrete regression. No
production change this increment; a documented RED oracle and the corrected fix
direction ship instead (P10: abort the refuted fix, report what was learned).

**What was tried.** A `snap_near_coincident_columns` pass over
`coplanar_overlay_multi`'s exact input polygons: cluster all input x-coordinates
that lie within `TAU_MODEL·(1+scale)` (anchor-bounded single-linkage, so no
coordinate moves more than the tolerance floor) and rewrite each to its cluster
representative *before* `split_all`. This is N48's "snap so both columns collapse
to one representative before the slab build," implemented at the earliest sound
point. It made the synthetic twin oracle
(`coplanar_overlay::event_column_merge_tests`) go green.

**Why it is wrong (the regression).** It tore an existing watertightness
invariant: `stage0::nary::nary_tessellated_group_stage0_meshes` failed with
`mesh_b: Stage-0 mesh must be watertight` — 15 boundary edges instead of 0. The
overlay's input-polygon corners are **boundary-shared**: they are the coplanar
face's boundary vertices, and the solid's *adjacent non-coplanar faces reuse
those exact `f64` vertices* for the shared edge. Moving a corner even by a
sub-tolerance amount desynchronizes the coplanar face from its neighbours and
opens a seam (T-junction / gap). Because the two near-coincident columns are
themselves *input corners* (two genuinely-distinct gear-B corners whose `p·e₁`
coincide — N48), you cannot merge those columns without moving a boundary corner.
N48's fix — whether phrased as snapping input x or snapping sub-segment endpoints
(which include those corners) — is therefore structurally incompatible with
Stage-0's boundary-sharing contract.

**Corrected fix direction (next, planned increment).** Leave every
boundary-shared corner exactly where it is; instead weld the **interior twin
lift-points only** — the near-duplicate crossing vertices the sweep mints on the
*other* side's edge, which are internal arrangement vertices (never external
corners). Concretely: a post-arrangement, post-coverage-check step (a sibling of
the step-6 fused-emission gate) that, for a pair of `exact_verts` within
`TAU_MODEL·(1+scale)` where **neither is an input-loop corner**, redirects the
loser index to the survivor and drops the resulting index-degenerate triangles.
This preserves boundaries by construction. It still carries the R0091
green-but-wrong hazard (welding un-relocated arrangement geometry can yield a
B-Rep χ the internal assay can't catch), so it must be certified by BOTH the full
release assay (0 WRONG, no CORRECT lost) AND — since the weld is downstream of
the arrangement — a direct check that the welded coplanar face stays watertight
against its neighbours (the `nary_tessellated_group_stage0_meshes` invariant),
plus re-running `twin_diag_r0012.rs` on the fresh operand meshes to confirm the
twin is gone. Open sub-question for that increment: whether a twin lift-point can
ever land on a *boundary* A-edge (shared, subdivided) rather than an interior
one — if so the interior-only filter must also propagate the removed subdivision
to the adjacent face, or wall loudly.

**Oracles / verification.** RED oracle
`coplanar_overlay::event_column_merge_tests::near_coincident_event_columns_do_not_mint_twin`
(`#[ignore]`d, synthetic: two distinct B corners 1e-6 apart in sweep-x, an A top
edge crossing the thin slab; asserts the minimum pairwise output-vertex gap is
the real feature scale, not ~1e-6). It fails today (twin present) and un-ignores
when the interior-weld increment lands. The refuting regression is
`stage0::nary::nary_tessellated_group_stage0_meshes` (watertightness of both
Stage-0 meshes).

**Sign-off:** solo-operator variant (P5). P10 outcome — the refuted approach is
reverted, not patched around; production `coplanar_overlay.rs` is byte-identical
to N48. Diagnosis-refinement entry per P2 Yang-increment clarification.

**Second refutation (2D-overlay interior twin weld).** The N49 "corrected fix
direction" above — weld the interior twin lift-points only, corner-first so no
boundary vertex moves — was implemented (`weld_interior_twins`, a step-5b sibling
of the fused-emission gate: union pairs of `exact_verts` within
`TAU_MODEL·(1+scale)`, elect a survivor corner-first, remap triangles, drop the
index-degenerate twin-slab). It is seam-safe (the `nary_tessellated_group_stage0_meshes`
watertightness invariant holds) and it DID fix R0012 (→ SUPPORTED_CORRECT, full
χ/watertight/volume oracle pass). But the full release assay REFUTES it as a
zero-regression increment: **4 previously-CORRECT cases regress to ERROR**
(F0063 patch-flood LabelMismatch; F0090 "azimuth-merge rims 41 vs 40 samples";
R0014 "undirected output edge not used by exactly two directed edges"; R0088
non-2-manifold), with SUPPORTED_WRONG still 0. R0098 was NOT fixed (its twin is a
different sub-case). Two structural faults, both fatal:

1. **Global-scale band over-merges.** The band `TAU_MODEL·(1+scale)` uses the
   GLOBAL maximum coordinate. In a far-flung model a near-origin rim (local
   magnitude ≪ global scale) gets a band far wider than its own f32 resolution,
   so legitimately-distinct adjacent rim samples (which do NOT render-collapse)
   are welded — dropping one sample is exactly F0090's "41 vs 40" and the
   R0014/R0088 topology tears. The render gate that the twin actually trips uses
   f32 precision at the vertex's LOCAL magnitude (`crates/kernel-v2/.../tessellate/mod.rs`,
   G1: two verts bitwise-equal after f32, or f32 cross product exactly zero),
   not a global model-tolerance band.
2. **The 2D overlay cannot predict the 3D render collapse.** `frame.lift` is an
   isometry, so 2D distances equal 3D distances, but 3D MAGNITUDE = |frame_origin
   + u·e₁ + v·e₂| differs from the 2D magnitude (R0098: 3D ≈ 1686 vs a much
   smaller 2D u,v). The f32 render floor is set by the 3D magnitude, so an
   overlay-level (2D) weld band is the wrong quantity in principle.

**Corrected scope (P10 — abort, do not tune the band).** Widening/narrowing the
overlay band to thread between "twin" and "legit sample" is the P9 tolerance-tuning
trap. The fix must live where 3D coordinates exist — Stage 4/6 (the natural
sibling of N47's moved-vertex weld, but reaching non-relocated arrangement
verts) or the kernel-v2 render path — weld at the f32-render-precision floor
computed from LOCAL vertex magnitude, and be NON-CHAINING (single-linkage
union-find collapsed dense rims; use an anchor-bounded or pairwise-isolated
cluster). Certify with the full release assay (0 WRONG **and no CORRECT lost**)
plus the Stage-0 watertightness invariant. The refuted `weld_interior_twins`
was reverted; production `coplanar_overlay.rs` remains byte-identical to N48.
Assay evidence this increment: baseline 239C/52E → weld 236C/54E (R0012 +1,
F0063/F0090/R0014/R0088 −4), 0 SUPPORTED_WRONG.

### N50 — f32-render-twin weld before topology emission (Stage 5/6; the shipped fix for R0012/R0098, task #166)

*(2026-10-14: `weld_f32_render_twins` and its `n50_f32_render_twin.rs` pins DELETED in cleanup Phase 0 — it had no production caller since I4-1 retired the arm; the §4.3 dedup of N56 is what recovers its cases.)*

**State:** HISTORICAL — SUPERSEDED — the shipped f32-render-twin weld was retired from production by N53 and confirmed as the sole real hack by N56 (its cases recover via §4.3 dedup; it regresses C0036). The dev-gated arm (`YANG_WELD_ENABLE=f32`) and the `weld_enabled` gate were DELETED by the §4.4.1 epic's I4-1 (2026-08-15); `weld_f32_render_twins` survives as a unit-tested banked primitive.

**Status:** SHIPPED. Implements the "corrected scope" N49 arrived at, in the
layer N49 prescribed (3D, output magnitude, f32-render floor, non-chaining).
Spec `specs/yang_n50_f32_render_twin_weld.md`.

**Mechanism.** A new `weld_f32_render_twins` (`stage4_correct.rs`) runs LAST in
`reconstruct_topology_stage4`, after Stage-4 relocation and the KV15b
sub-resolution collapse, immediately before `emit_topology` (whose output
vertices are 1:1 with `mesh.verts`). It groups live vertices by their f32
**bit-key** `[(x as f32).to_bits(), (y…), (z…)]` and, for any cell holding two
distinct verts, `collapse_vertex`es the victim onto the min-index survivor
(iterated to a fixed point). This is the exact G1 render-collapse criterion
(kernel-v2 `f32_render_degenerate`, B2 clause: two verts bitwise-equal after f32
rounding) applied at the producer, so an output edge that would collapse in the
f32 render buffer is welded before it ever reaches tessellation.

**Why the f32 bit-key answers both N49 refutations.**
- *Fault 1 (global-scale over-merge):* the f32 bit-key is **local by
  construction** — its resolution at a vertex is `|coord|·2⁻²³`, so a near-origin
  rim pair keeps a tiny cell and is never merged, while a far vertex (R0098 mag
  1686, cell ≈ 2e-4) is measured at its own scale. Grouping by exact cell is an
  equivalence relation, so the weld never single-linkages across distinct render
  cells (the F0090 rim-drop hazard). Unit oracles
  `n50_f32_render_twin::{f32_distinct_pair_is_not_welded,
  near_origin_pair_survives_when_far_vertex_present}` pin this: an f64-distinct
  pair 1e-7 apart (inside the model band — N47 *would* weld it) and a near-origin
  1e-6 pair beside an R0098-scale far vertex are both LEFT INTACT.
- *Fault 2 (2D can't predict 3D):* the weld runs where the final 3D output
  coordinates exist, so it measures the same magnitude G1 does. Oracle
  `r0012_world_magnitude_twin_welds` uses R0012's actual pair (mag ~72, gap
  1.15e-6 > `TAU_MODEL`) — a model band misses it; the f32 key at mag 72 catches
  it because it collapses in the render buffer.

**Root cause is unchanged and upstream (N48/N49).** The twin is still minted by
near-coincident Stage-0 overlay sweep-event columns; N50 is emission hygiene (the
same posture as KV15b and N47), not a producer fix. Both overlay-level source
fixes remain refuted, so the 2D RED oracle
`coplanar_overlay::event_column_merge_tests::near_coincident_event_columns_do_not_mint_twin`
stays `#[ignore]`d BY DESIGN (it documents the un-fixed producer), with its
ignore reason updated to point here.

**Certification (I4, the gate N49's second refutation failed).** Full release
assay: **239C/52E → 241C/49E, 0 SUPPORTED_WRONG, no CORRECT lost**. Per-case
`results.json` diff is exactly R0012 ERROR→SUPPORTED_CORRECT and R0098
ERROR→SUPPORTED_CORRECT (F0072's ERROR↔TIMEOUT budget artifact restored to its
stable ERROR entry). The Stage-0 watertightness invariant
`nary_tessellated_group_stage0_meshes` still passes (N50 never touches
boundary-shared corners — it welds render-coincident output verts downstream of
the overlay). Recipe: `ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=120 cargo test -p
test-harness --test assay_kv2 --release full_corpus_categorized -- --ignored
--nocapture` (276s).

**Scope / limitation.** Addresses the B2 coincident-pair class (verified: the
R0012/R0098 collapsing pairs share an f32 bit-key). A pure B3 collapse (three
f32-distinct verts f32-collinear, no coincident pair) is a separate class not
covered here; none observed in the corpus.

**P9/P10.** The criterion is the render buffer's own definition of "same point"
(exact f32 equality), not a widened acceptance band; the pass only collapses an
already-render-degenerate output edge. Probe `YANG_F32_WELD_PROBE`.

**Sign-off:** solo-operator variant (P5); red-first unit oracles + adversarial
safety oracles (P3/FIP Phase 4); assay + Stage-0 watertightness as
implementation-blind checks (I4); this entry (P2 Yang-increment clarification).

### N52 — Re-scoping the Stage-4 "LRR cluster": it is a heterogeneous hard tail, NOT one relocation-region class waiting on the §4.4.1/§4.5.2 mesh-update (diagnosis, task #167)

**State:** HISTORICAL — DIAGNOSIS/RE-SCOPE (task #167). The "LRR cluster" is a heterogeneous tail; routing recorded here feeds the #169 triage. No standing divergence.

**Status:** DIAGNOSIS + reusable probe (no fix — no case is a clean single-session
increment). Corrects the framing carried by this file's N2 note
(`:502-517`) and the roadmap (`yang_functional_roadmap.md:3828` "The LRR class
stands at 14 genuine relocation-region cases — the N2 mesh-updating epic remains
the top target"). That framing implies wiring the built-but-unwired Fig-11
primitives (`stage4_update::stage4_mesh_update`, `stage4_dt::{eval_uv,d_of_t}`)
would clear the cluster. **It would not** — a per-case reject-site census shows
the failing vertices are scattered across at least six distinct root classes,
most of which never reach a relocation region.

**Reject-site census (release `single_case`, HEAD; the `boolean_*` /
`auto-union` wrappers hide these inner reasons):**

| Case | Failing vertex | Inner reason | Root class |
|---|---|---|---|
| R0003 | 4233 → 8508 (chained) | `OffCurveBeyondChordBand` | cone∩plane conic arc under-sampled — **multi-map** over-band chain |
| R0044, R0096 | 11, 7 | `LocalRefinementRequired` | torus∩torus degree-4 (explicit STOP `stage4_correct.rs:2879`, M5) |
| C0065, R0074 | 8, 89 | `OffCurveBeyondChordBand` | torus∩plane solver EXISTS + runs (`relocate_onto_implicit_pair`, KV6d Tier B block); coarse mesh closes the grazing loop early/small, relocation drags it OUTSIDE the box face → bounded-face-containment STOP. Mesh-RESOLUTION (#137 refinement), NOT a missing solver — see 2026-07-15 note below |
| R0038 | u32::MAX | `LocalRefinementRequired` | `site=degenerate_no_longedge` — **3 mutually-degenerate relocated triangles** (a collinear fan around v19), a genuine §4.5.2/§4.5.3 degenerate cluster (NOT a vocabulary gap — the earlier guess was a stale-line-number artifact) |
| R0009 | — | `InvalidBooleanOutput` | not a relocation reject at all |
| R0017 | — | `AmbiguousCurve{0,0}` | Stage-3 selection, upstream of Stage-4 |

Only R0003 rejects in a conic band gate; every other surveyed case shows
`n_over=0` in the conic relocation maps (probe `YANG_LRR_PROBE`).

**Why the paper §4.5.1 "optimize across boundaries" recovery converts ≈0 cases
here.** §4.5.1 (`yang2025:672-689`) removes an erroneous run bounded by two
converged points on the same surface and re-derives it. We have an advantage the
paper lacks — the exact analytical SSI curve — so "re-derive" is just projecting
onto the closed-form curve we already compute. The safe, faithful trigger is the
paper's own certificate: the over-band vertex is INTERIOR-bounded (a within-band
vertex at both a smaller and a larger curve-parameter `t` on the same curve).
The probe's `YANG_LRR_VERDICT all_over_band_interior_bounded` is **false for
R0003** and moot for every other case (no conic over-band vertices), so the
faithful interior-bounded recovery converts **zero** corpus cases. Confirmed
empirically: R0003's failing ellipse arc has over-band runs of **12·. ·15·I ·17·
· 8·E · 8** (`seq=EEEEEEEEEEEE...............IIIIIIIIIIIIIIIII........EEEEEEEE`),
i.e. the failing terminus (v4233) is in an END run, and relaxing the cone-ellipse
gate alone just advances the STOP to a different over-band curve (v8508) — a
multi-map chain, not a single §4.5.1 region.

**Consequence for the epic.** The productive path is NOT "wire the mesh-update
and the cluster falls." It is the same per-case bespoke-handler cadence the N38–
N50 increments used, now targeting the census's actual root classes in priority
order: (1) **M5 torus∩torus** degree-4 SSI (R0044/R0096) and **#137 near-tangency**
torus∩plane (C0065/R0074) are the two largest sub-groups and are already
first-class roadmap items; (2) **R0038 is the documented R0021/R0072 CDT-mesh-update
class** (`YANG_LRR_STOP site=degenerate_no_longedge`): 3 relocated triangles
(83=[23,19,18] / 84=[18,19,14] / 85=[15,14,19]) whose FIVE distinct vertices
(14,15,18,19,23) are **exactly collinear** (all at z=13.256..., xy-direction ratio
2.269 to 6 figures) — a run of `moved` intersection vertices monotonic along a
straight constraint line, so every triangle between them spans the curve and
collapses to zero area. Each degenerate triangle's `long_edge_off` off-vertex sits
on a long edge shared with ANOTHER degenerate triangle, so the existing
split-into-non-degenerate-neighbour arm never fires. **The naïve fix — an
edge-collapse of the collinear-redundant vertices — is EXPLICITLY PROHIBITED** by
`specs/yang_n2_stage4_cdt_mesh_updating.md` §2 (P9/P10): the sliver's short edge is
a *real* edge at model scale, so collapsing it moves neighbour geometry and yields a
watertight-but-WRONG mesh (the R0091 silent-wrong this campaign exists to catch).
The faithful fix is the **per-patch parametric-domain CDT re-triangulation** already
designed in that spec (§3) — the unwired Fig-11 mesh-update primitives
(`stage4_update`/`stage4_dt`). That is DESIGN-status, reviewer-sign-off-required,
NOT a drive-by. (3) R0003 needs BOTH a certified multi-curve arc relocation AND an
ellipse×hyperbola (same-cone, two-plane) junction handler — a two-part increment,
not a drive-by. **Corrected claim on the mesh-update:** it IS the right tool for the
`degenerate_no_longedge` / R0021-class sub-group (R0038 confirmed), just not for the
M5/#137/producer-fault majority — and even there the tool is the CDT re-triangulation,
NOT the prohibited collapse.

**Deepened tooling (this session, later commit).** The five Stage-4 `u32::MAX`
STOP sites are now env-tagged (`YANG_LRR_STOP site=chord_band_none | no_skip_audit
| merge_budget | split_max_passes | degenerate_no_longedge`), the no-skip audit
prints unclaimed / extra endpoints with their `curves0` curve types
(`YANG_LRR_UNCLAIMED` / `YANG_LRR_EXTRA`), and the degenerate give-up point dumps
each remaining degenerate triangle (`YANG_LRR_DEGEN tri=.. verts=.. long_edge=..
off=.. inc_count=.. nbr_degen=.. moved_a/c/b=..`). All read-only, env-gated,
byte-identical when off; this is how a `u32::MAX` LRR case is localized to its
true site in one run.

**Tooling shipped.** `YANG_LRR_PROBE` (stage4_correct.rs, gated, read-only,
byte-identical when off): dumps every conic relocation candidate grouped by curve
identity, sorted by parameter `t`, as an over-band run sequence (`.`=within-band,
`I`=over-band interior-bounded, `E`=over-band end/unbounded), plus a per-case
`YANG_LRR_VERDICT`. This is the diagnostic that localizes a §4.5.1-recoverable
region vs a genuine multi-map / near-tangent / vocabulary wall. 301 yang-rs lib
tests green; probe is env-gated so all tiers are byte-identical when unset.

**P9/P10.** No band was widened and no fix shipped — the "relax the gate"
experiment (v4233→v8508) was a throwaway used only to prove the multi-map chain,
then reverted. Committing a recovery that converts 0 cases would be speculative
infra (contra the roadmap's "build differential testing as part of the port, not
future audit" discipline); the honest increment is this re-scoping + the probe.

### #137 (2026-07-15): C0065/R0074 — the torus∩plane solver EXISTS and RUNS; the blocker is mesh RESOLUTION near the grazing loop (probe `YANG_TORUS_PROBE`)

**State:** HISTORICAL — DIAGNOSIS (task #137). Self-correcting investigation record; superseded by the follow-up below.

**Self-correction.** An earlier same-day note here claimed C0065/R0074 were "a
MISSING torus∩plane degree-4 SSI solver" (commit c23bebbd). **That was wrong**
(P10 — abort the wrong diagnosis and report what was learned). Deeper tracing
(`YANG_TORUS_PROBE`, added this session) shows the torus∩plane solver is **already
built and wired**, and it **runs on both cases**:

- The solver is `stage4_relocate::relocate_onto_implicit_pair` — Gauss-Newton
  projection onto {F_torus=0, G_plane=0} using the two surface normals, with a
  tangency STOP (`det ≤ rank_eps`). `surface_value_and_normal` supports `Torus`.
  This IS the paper's §4.3.1 numeric projection. It is wired in the **"(2t) KV6d
  Tier B" torus block** (`stage4_correct.rs:3479+`): every intersection edge
  bearing exactly one torus + a transversal partner has its endpoints relocated
  onto the exact torus∩surface curve. (The earlier "vertex is unclassified → no
  solver" reading was a red herring: the torus block builds `vert_torus` from the
  raw incidence map `inc0`, NOT from the conic `vert_*` maps the `YANG_V_PROBE`
  dump checks, so a torus vertex is *correctly* absent from all conic maps.)

**What actually happens on C0065** (`YANG_TORUS_PROBE`, subtract): the torus block
relocates vertex 8 = `[1.45,-0.219,0.5]` onto the true torus∩plane curve at
`[1.45,-0.384,0.5]` — a move of `rho=0.165`. It PASSES the displacement gate
(`gate=0.335 = 2·d_ε/sinθ`, sinθ=0.256 near-tangent). It then FAILS the
**bounded-face containment** check (`stage4_correct.rs:3729`): the relocated point
|y|=0.384 lies OUTSIDE the box cutting face's hull (|y| ≤ 0.25) by far more than
d_ε → `OffCurveBeyondChordBand`. The code block documents this case by name
(`:3620-3634`).

**Root cause — mesh resolution, exactly as the task title says ("face-gap under
sagitta → mesh topology ≠ exact topology").** The plane x=1.45 grazes the outer
equator (radius 1.5, gap 0.05). The COARSE torus tessellation (d_ε=4.28e-2, minor
radius 0.3) closes the grazing intersection loop EARLY and SMALL — its mesh
vertices (like vertex 8) sit *inside* the box face. But the TRUE analytic loop is
larger (extends to |y|=0.384, φ∈[−16.6°,16.6°]). So relocating the coarse mesh
loop onto the true curve drags it outside the partner face. The mesh topology does
not match the exact topology because the tube is under-sampled where the plane
grazes it. This is a genuine loud STOP (never silent-wrong), correctly deferred to
the §4.3.3/§4.3.4 near-tangency **refinement** increment.

**Consequence — the remaining #137 work is REFINEMENT, not a solver.** The faithful
fix is the paper's §4.3.3/§4.3.4: detect the near-tangent small loop
(surface-normal grazing angle small / loop under mesh resolution) and refine the
torus tessellation there (or subdivide the intersection loop) so the mesh loop
matches the true curve extent BEFORE the boolean, so arrangement vertices land near
the true curve and relocation stays inside the partner face. Numbers to reproduce:
C0065 vertex 8 move 0.165, true curve |y|=0.384 vs box |y|≤0.25, sinθ=0.256,
d_ε=4.28e-2. Corrects the stale census row (not a "missing solver," not a
"tangent STOP / det≤rank_eps"). Related: R0038 (plane-tangent-CYLINDER degenerate
strip) refuted as a CDT case, also under #137
(`specs/yang_n2_stage4_cdt_mesh_updating.md` §5c.10); R0044/R0096 are the separate
torus∩TORUS M5 pair. Probe `YANG_TORUS_PROBE` (banked, env-gated, byte-identical
off) prints each torus-vertex relocation move vs the displacement gate vs d_ε.

#### #137 (2026-07-15, follow-up): resolution ALONE is not the fix — it flips the loud STOP into a silent-wrong (`SUPPORTED_WRONG`). The real blocker is exact grazing-corner junction assembly.

**State:** HISTORICAL — DIAGNOSIS (task #137). Establishes that resolution alone flips loud STOP → silent-wrong; the standing work item is the #137 grazing-corner epic (spec `specs/yang_137_torus_plane_grazing_corner.md`), tracked in the roadmap, not a paper deviation.

The note above concludes "the remaining #137 work is REFINEMENT." **A controlled
resolution sweep on C0065 refutes the "just refine" reading** — refining the torus
alone makes the case *worse*, not correct. Method: temporarily force a global rim
segment floor (`YANG_NSEG_FLOOR`, the dev-only debug knob at
`stage1_tessellate.rs:271`) and re-run `ASSAY_CASE=C0065 single_case`. The closed
torus's toroidal density is `n_theta = eq_ring.len()` (`tessellate_torus_closed`,
`patch_tessellators.rs:362`) — it is set by the **equator circle's rim
tessellation** (the global `stage1_tessellate_min_segments` n_seg, ≈12 at
production for this model), NOT by `tessellate_torus_face`'s local `d_eps` and NOT
by the trimmed-band `tessellate_torus_patch` path. Sweep result:

| global rim N | outcome |
|---|---|
| 12 (production), 24, 48 | `ERROR` — `OffCurveBeyondChordBand` at vertex 8 (loud STOP) |
| 64 | `SUPPORTED_WRONG` — 112 unpaired edges, V504−E1397+F894 = χ=1 (≠2) |
| 96 | `SUPPORTED_WRONG` — 164 unpaired, χ=1 |
| 160 | `SUPPORTED_WRONG` — 272 unpaired, χ=−1 |

**Why the coarse STOP actually fires (per-vertex artifact, not a whole-loop
error).** At production density the mesh puts a vertex EXACTLY on the outer-equator
ring (z=0.5): C0065 vertex 8 = `[1.45,-0.219,0.5]`, z=0.5 exact. The true
torus∩plane(x=1.45) curve at z=0.5 is the equatorial extreme |y|=0.384 (outer
radius 1.5), so `relocate_onto_implicit_pair` drags that ONE vertex out to
`[1.45,-0.384,0.5]` — outside the box face (|y|≤0.25) → the containment STOP. It is
a single equatorial-ring vertex whose nearest true-curve point is the loop's y
extreme, not evidence that the whole mesh loop escapes.

**Why fine resolution is worse.** At N≥64 no mesh vertex lands on the exact
equatorial ring, so every relocation is tiny (`YANG_TORUS_PROBE`: rho ~1e-3, all
inside the gate and the face hull) and the torus block PASSES. But the x=1.45
loop's mesh max is still only |y|≈0.23 (`v68=[1.45,-0.230,0.63]`) — it still does
not reach |y|=0.25, while separate mesh vertices DO sit on the box y=−0.25 face
(`v69=[1.44,-0.25,0.64]`). The x=1.45 torus loop and the y=−0.25 face curve
therefore **never share an exact corner junction** (the true 3-surface point
torus∩plane_x∩plane_y at `[1.45,-0.25,{0.372,0.628}]`), so the downstream topology
assembly leaves the loop end dangling → unpaired edges → χ≠2.

**Corrected scope.** #137's grazing-loop case needs BOTH (a) local mesh refinement
of the grazing band (§4.3.4/§4.5.2) AND (b) exact grazing-**corner junction**
insertion + loop stitching (torus∩plane_x∩plane_y via
`relocate_onto_implicit_triple`, then split/route the loop across the box face
boundary — the §4.5.1/§4.5.2 across-boundary machinery). Refinement without (b)
converts a correct loud ERROR into a silent `SUPPORTED_WRONG`, so **the current
STOP is load-bearing and must stay** until (b) exists. This corrects the earlier
"remaining work = REFINEMENT" framing. No production change this session (probe
enrichment only; corpus byte-identical 241C/0W/49E). The N≥64 `SUPPORTED_WRONG` is
only reachable via the dev-only rim floor — the corpus never tessellates this torus
finer than N=12, so there is no live silent-wrong to gate today (adding a
resolution-independent grazing guard now would be speculative P9 infra, cf. N52).

### N53 — Retire the four non-compliant tolerance welds (Yang-paper-compliance north star, #169 / #170)

**State:** HISTORICAL — CORRECTED by N55/N56 — the "four non-compliant welds" premise was largely wrong (3 of 4 are genuine paper operations, reinstated with corrected criteria). Standing residue: `f32` stays retired (recorded in N56). Retained as the record of the compliance-ratchet arc.

**Deviation being REMOVED, not added.** Four downstream vertex welds had
accumulated to green individual corpus cases; each violates the exact-arrangement
premise (Cherchi B6, "never a tolerance weld") and masks an upstream
near-coincident-minting defect rather than fixing it. Per the project north star —
build the kernel on the Yang 2025 paper — a case that stays `SUPPORTED_CORRECT`
only because of a tolerance weld is a **false green** (P9 "right answer for the
wrong reason"), not a real capability. They are retired (off in production; three of the four were later reinstated
COMPLIANTLY by N55/N56 with retightened criteria, and the last gated arm —
`f32` — plus the `weld_enabled` gate itself were DELETED by the §4.4.1 epic's
I4-1, 2026-08-15).

The four (audit 2026-07-16):

| tag | mechanism | criterion (why non-compliant) | root defect it masked | compliant replacement |
|---|---|---|---|---|
| `f32` | `weld_f32_render_twins` (N50) | f32 bit-key rounding | ~~Stage-0 overlay near-coincident event columns~~ **(N56: the ONLY real hack — render-precision, not geometric; regresses C0036)** | **STAYS RETIRED (N56):** redundant — its cases recover via §4.3 dedup below |
| `coincident` | `weld_coincident_relocated` (N47) | `TAU_MODEL·(1+scale)` | ~~same~~ **(N56: mis-bucketed — it IS Yang §4.3 curve-point dedup)** | **DONE (N56):** genuine §4.3 (both verts on curve), reinstated always-on; 0-conversion (near-tangency infra) |
| `subfeature` | inline §4.4.1(b) merge | absolute `MIN_FEATURE_SIZE` floor | ~~missing §4.4.1 mesh-update~~ **(N55: mis-bucketed — it IS §4.4.1(b), wrong criterion)** | **DONE (N55):** retighten criterion to `TAU_WORK·(1+scale)` → compliant always-on merge; recovers R0055/F0056/F0057/F0059 |
| `subres` | `collapse_subresolution_intersection_segments` (KV15b) | absolute `TAU_MODEL` segment length | ~~Stage-0 overlay sub-resolution crossing mint~~ **(N56: mis-bucketed — it IS Yang §4.3 curve-point dedup)** | **DONE (N56):** retighten to scale-relative `TAU_MODEL·(1+scale)`, reinstated always-on; recovers R0076/R0088/F0078/F0079/F0084 |

**Measured cost (release assay):** `241C → 228C`, **0 WRONG**, 62E (was 50E). The
13 cases that revert to a **loud STOP** (never a silent-wrong — a weld only ever
*suppresses* a STOP; retiring it can only re-expose one): render-collapse
`f32`/`coincident` — R0012, R0098, R0055, F0078, F0079; render-CDT ring/patch —
F0056, F0057, F0059, R0088; reassembly / boolean — F0084, R0072, F0090; KV15b
`subres` — R0076. (F0072 was already ERROR; its off-run TIMEOUT is a 120s-budget
artifact, not a weld dependency.) Most trace to ONE root — the Stage-0 coplanar
overlay minting near-coincident twin vertices (the N48 diagnosis) — which is also
the root of the F0082/R0095 non-2-manifold bucket that #169 Phase B refuted. So the
single highest-leverage compliant fix is the **Stage-0 exact event-column merge**;
`subfeature` is subsumed by wiring the banked §4.4.1 mesh-update.

**Why this is not a regression to fix by re-adding a weld:** the honest 228C is the
true compliant baseline. The retired cases climb back via the compliant
replacements (Stage-0 canonicalization, §4.4.1 wiring, §4.5.2 refinement), which
fix the *mint site* so the twins never exist — not the render/output symptom. The
weld A/B delta (`YANG_WELD_ENABLE=all` minus production) is a standing compliance
ledger that may only **shrink**; a PR that widens it (a new tolerance weld) is
caught loudly. Supersedes the shipped-fix framing of N47 and N50 (both now retired
from the production path). Their unit oracles stay green unchanged — they exercise
the weld functions DIRECTLY (`weld_coincident_relocated` / `weld_f32_render_twins`
on a fixture mesh), so they test the still-callable primitives, not the production
wiring. Kept compliant (exact, not
tolerance): the Stage-0 exact interner, `Frame::snap`, `merge_same_plane_patches`
(surface-identity on `TAU_WORK`), `dedup_single_pp_line`, and the shared
`collapse_vertex` primitive.

### N54 — Stage-0 event-column canonicalization is REFUTED at the overlay level (the N53 "compliant replacement" for `f32`/`coincident`/`subres` does not work as specced, #170)

**State:** HISTORICAL — REFUTATION (task #170, P10). Overlay corner-move tears the bit-exact Stage-0 seam; #170 as specced is dead, and N56 made its target (render twins) MOOT. Retained for the corrected-scope options should the twin-mint class resurface.

**A refutation, not a shipped mechanism.** N53's headline compliant replacement
for three retired welds was "Stage-0 exact event-column merge" — canonicalize
the near-coincident sweep columns that mint the render-collapse twins (N48
diagnosis). Spec `specs/yang_stage0_event_column_canonicalization.md` §3
proposed doing this by rewriting an **input-corner x** to a shared canonical
column before `split_all`, guarded to "interior-only" columns (not on the
overlay's union perimeter). Implemented behind `YANG_STAGE0_COLMERGE`, unit
red/green demonstrated. Then the spec's own §4 step-2 de-risk gate **failed**:
`YANG_STAGE0_COLMERGE=1 cargo test -p yang-rs` breaks
`nary_tessellated_group_stage0_meshes` watertightness (`mesh_b` → 12 non-shared
boundary edges). That IS the N48 seam-tear, reproduced by the mechanism that
claimed to avoid it.

**Root cause — the union-perimeter interior guard is the wrong invariant:**

- Stage-0 emits, per operand, a mesh whose OVERLAP region comes from the
  overlay and whose NON-OVERLAP region comes from independent tessellation, and
  stitches them by **bit-exact** `f64::to_bits` vertex equality.
- **Every** input corner of the overlay lies on its own operand's coplanar-face
  boundary — the seam shared bit-exactly with that operand's non-overlay mesh.
  A corner can be strictly interior to the *union* yet still on its own face
  boundary: the failing test's mover is a **tool-rim** vertex (r=1) inside the
  larger cylinder cap (r=2) — interior to the union, but on the tool disc's own
  rim (shared with the tool side wall).
- So moving ANY corner by even **1 ulp** desyncs the two meshes at that
  bit-exact seam → non-watertight. (The corpus clusters that actually fired
  were 1-ulp ~1e-16 near-duplicate rim samples from independent circle
  tessellations — not even the ~1e-6 projection twin — but the tear is the same
  for any corner move.)

**Consequence.** The overlay `ExactPoint2`-corner is the wrong lever; no corner
is safely movable there. Corrected directions (each a NEW spec — P10, do not
improvise): **(a)** unify only minted INTERIOR arrangement verts (`y_at`
lift/crossing points, absent from every non-overlay mesh) — but that is vertex
welding, N49-refuted at the overlay level, so a viable form must weld in 3D at
the render floor on non-corner verts (the retired `weld_f32_render_twins`
scope), which argues the render-collapse belongs to a 3D Stage-4/5 pass, not a
2D overlay change; or **(b)** canonicalize at the `stage0/` mesh-emission level
where both overlap and non-overlap emission see the same canonical coords.

**Disposition.** Reverted; production byte-identical (baseline unchanged at
`228C/0W/63E`, N53). RED oracle `near_coincident_event_columns_do_not_mint_twin`
stays `#[ignore]`d with the N54 reason. The N53 climb-back plan is amended: the
`f32`/`coincident`/`subres` render-twin reverts remain LOUD STOPs until an (a)-
or (b)-shaped fix is specced and de-risked; the `subfeature` weld's replacement
(wire §4.4.1, #169 Phase B) is unaffected and is now the next compliant lever.

---

### Legacy ↔ new-crate cross-reference

The legacy **D1–D14** entries scope to `crates/kernel/` and do **not** imply
new-crate coverage. Map (legacy → new-crate analog):

| Legacy (kernel) | New-crate (yang-rs) |
|---|---|
| D1 (CDT in §4.4.1) | **N2** (Stage-4 remesh absent) |
| D3 (§4.5.4 self-intersection) | **N6** |
| D4 (§4.5.2 localized refinement) | loud `LocalRefinementRequired` STOP (pr-yr10b) |
| D9 / D10 (§4.1.2 CDT / d_ε density) | **N5** |
| D13 / D14 (Gauss-map / NURBS scope) | loud `CurvedSurfaceNotYetSupported` (Sphere/Cone) |

---

---

### N61 — Stage-1 curved chart CDT skipped §4.1's domain triangulation (KV14 Slice G, 2026-09-11)

**Paper:** §4.1 (`refs/text/yang2025_hybrid_boolean.txt:404-407`) — "we first
triangulate the rectangular u-v domain until reaching the given distance
tolerance d_ε. Then, for each boundary curve, apply constrained Delaunay
triangulation (CDT) … to retriangulate the two adjacent surfaces around the
boundaries."

**Implementation (before):** `tessellate_lateral_holed_cdt` (KV14 Slices
A/B/D/E) unrolled the face's boundary loops into the isometric chart and ran
`cdt_polygon_with_holes_floodfill` — boundary vertices only, no Steiner
points. A rim vertex adjacent to a densely sampled window / surface-pair
chain gets fanned across several rim steps; the flat triangles' radial
deficit `r(1 − cos(Δθ/2))` exceeds d_ε, which Stage 3's bands (the N46
generator band, the KV9 pair bands) and Stage 4's 2·d_ε corridor all read
back as the mesh's promise.

**Measured:** R0026 face 2 — 11 of 151 interior edges at 39.0°–40.9° vs a
32.7° rim step, 1.50 × d_ε ⇒ `AmbiguousCurve{2,0}` (the band was right).
Corpus census (`YANG_S1_CHART_LOG`): 453 cylinder chart faces in 28 cases; 29
faces in 7 CORRECT cases up to 6.86 × d_ε (R0046), silent.

**Fix (cylinders):** seed the chart with the domain grid at `h = r·Δθ_seed`
(`cdt_polygon_with_holes_refined_seeded`), lift Steiner points onto the
cylinder (`BRepFace{u=θ, v}` sources), postcondition on every interior edge
with a ≤ 3-halving ladder and the typed `Stage1ChartChordBound` STOP
(`stage1_tessellate/chart_chord.rs`; spec `yang_stage1_curved_holed_patch.md`
§"Slice G"). Category-identical corpus (281C / 0W / 25E / 4EE / 0T); R0026
advances to Stage 4.

**State:** RESOLVED (2026-12-31, roadmap F5b item 3 increment 2). The
seeded refinement was a stand-in for the paper's grid on cylinders only,
and cone charts had none. Both kinds are now meshed as §4.1.1 + §4.1.2
describe (`stage1_tessellate::face_mesh::mesh_face_on_chart`): the face is
charted on its surface's parameter domain from its loops, the rectangle it
covers is split four ways until every cell passes Theorem A.2 at the
face's d_ε, and the grid's nodes inside the face are triangulated once
with the re-sampled boundary. `cylinder_seed_step`, the halving ladder and
its `Stage1ChartChordBound` stop, the universal cover, the ribbon and the
cone development are deleted. Corpus 359C / 0W / 10E / 5EE, no case
changing category; 3,718 face meshes in 66 cases. The readings the mesher
had to take where the paper is silent are N125 (UNSIGNED). Related: N9
(planar no-Steiner CDT — a plane has no chord error, so N9 stays
PERMANENT).

### N62 — §4.5.2 refines the WHOLE op, not the traversed patches + one-ring (flipped always-on 2026-09-17, C0065)

**Paper:** §4.5.2 (`refs/text/yang2025_hybrid_boolean.txt:659-670`) — "we
increase the mesh resolution of the parametric surfaces associated with the
erroneous regions … the surfaces requiring refinement include those traversed
by C_p (red regions) and the neighbors of a ring of them (orange regions). We
then compute the intersections between the meshes only in the refined
regions … the curve bounded by them is used to replace the original."

**Implementation:** `boolean::refine_452` — on a typed Stage-4
`Stage4RegionInvalid` (the paper's "point pairs that cannot converge to a
distance of 0 within their domains", after §4.5.1 has refused), re-derive
BOTH operands' Stage-1 discretization at `d_ε/2` then `d_ε/4`
(`with_refined_chord` + `retessellated_at_current_d_eps`) and re-run the
whole op; adopt a rung's body only at ZERO unpaired undirected edges AND
zero improper contacts (Q3 clause 4, both halves), abort on a
non-decreasing rung (clause 2), fixed budget (clause 3). Locality — the
red/orange region and the spliced curve — is not implemented; the whole op
is refined and re-intersected. That is strictly MORE refinement than the
paper asks for, so the intersection curves are at least as accurate;
locality is the paper's efficiency measure, not a correctness condition. The
cost is a second and third full pass, paid only by an op that has already
failed loud (measured: R0038 0.4 s total, R0050 ≈ 3 s, C0065 1.7 s).

**Trigger semantics kept faithful:** the paper's ordering (§4.5.1 first,
then refinement, repeated while failure persists) and its termination
argument (mesh intersections converge to the surface intersections under
refinement — for transversal pairs; Q3 clause 1's transversality entry gate
is still deferred, so a tangential member pays the bounded ladder and keeps
its STOP: R0038, R0050 measured byte-identical under the flip).

**First customer:** C0065 (`specs/yang_452_local_refinement.md` §7) — the
first MONOTONE ladder in the family: d_ε/1.5, /2 STOP on the same reason at
a moved vertex, /3 and /4 converge (0 unpaired, 0 improper, all eight
torus∩wall∩wall corners exact), no oscillation between failure kinds, and
no tangency anywhere on the pair (the x = 1.45 wall crosses the torus at
≥ 14.8°). §6.7's re-open criterion, met.

**State (2026-10-17): OPEN — reopened by the compliance matrix (M-1, L-2).**
The loop is faithful in its trigger and its step (refine, repeat until the
failure set is empty; the ceiling is LOUD since 2026-10-16, N66 amendment).
Two of §4.5.2's locality clauses are not built, and the RESOLVED text below
silently dropped the first. (1) The refined op is recomputed WHOLE
(`boolean.rs:783`, `boolean_once` on the refined operands); the paper
computes "the intersections between the meshes only in the refined regions"
and replaces the original curve by "the curve bounded by" p_f and p_b
(`:661-671`) — no p_f / p_b identification, no splice. (2) The region is the
faces at the failure SITE plus one ring (`boolean/failures.rs:1315`
`region`), not "those traversed by C_p" plus one ring: C_p is never walked,
so a long erroneous span crossing several faces refines the faces at its
STOP vertex and reaches the rest one ring per iteration, if at all. The
whole-op recompute was graded "strictly more refinement" when DELEGATED;
under A15.7 that rationale is unsigned, and the loud-ceiling worklist
(`docs/yang_tail_triage.md` §"the loud ceiling") is where locality is to be
measured. **Measured 2026-10-17 on R0044 (the whole-op recompute's
first cost customer):** the cost was NOT the recompute's breadth — Stage 2
spent 75 % of each run in a quadratic detection port (N95, RESOLVED the same
day: R0044 1194 s → 612 s alone, CORRECT in the corpus), and Stage 4 spends
most of the rest in the §4.5.3 sweep's per-removal whole-mesh Phase A. The
locality gap itself stands: R0044's region is EVERY face of the gear, because
a planar cap traversed by C_p has every flank in its one-ring — which is the
paper's rule read literally, so the deviation is the region's SOURCE, not
its breadth. **L1 LANDED 2026-10-17** (`specs/yang_452_cp_region.md`): the
collected OffCurve failures and every boundary-domain fire name the faces
their C_p span traverses (`stage4_correct::IsectGraph::cp_span`, along the
intersection polyline to the nearest successfully optimized points);
corpus 350C unchanged, the walk measured active on four of the seven
loud-ceiling cases (R0070: 149 of 215 regions grew). Open: L2 (N84, every
T1 collected) and the splice (L3, deferred — §5 of that spec).
**Measured 2026-12-23, at ceiling 64** (that spec's §5; print-only census
per rung, corpus and rigid-motion sweep). Weighted by the share of
triangles outside the refined region, the whole recompute spends at most
211 of 1,368 s of loop time over the corpus (61 cases, 170 rungs) and 987
of 5,573 s over the moved builds (270 builds, 636 rungs) on what a local
recompute would skip; at ×32 and ×64 the share is 0.3 %, because a face
refined ×k carries k² the triangles, so the splice lowers neither the
ceiling's time nor its memory (N67). The cases where it would save are
R0019 and F0067, by minutes. A failure naming no face of the region just
refined: none in the corpus's 88 failing rungs, 3 of the sweep's 359 (R0046
motion 3, P0026 motion 2), each after a run that ended at its first stop
(N84), none shown to be made by the recompute. The splice has no measured
outcome customer. State unchanged: OPEN, the sign-off is the owner's. The loop has no direct yang-rs pin for its adoption and ceiling
behaviour (only kernel-v2's `s452_domain_lens_corner.rs`,
`s451_transit_neighbour_side_chain.rs` and
`s4_ellipse_pair_corner_chain.rs`; matrix `s451 F8`). The 2026-10-14 State
follows for the record.

**State (2026-10-14):** RESOLVED 2026-10-14 (faithful cleanup Phase 1c, `specs/yang_452_refinement_loop.md` §6): the whole-op ladders are DELETED; `boolean::refine_loop` refines the FACES every failure names plus one ring (`failures::region`) by the paper's step (density ×2 per face, `BRep::refined_by`; the under-resolution certificate names the first rung, `density_for_demand`) and re-runs until the failure set is empty, stopping when the set comes back identical twice (the paper's convergence argument, negated). The apex-centred lens of P0031 (the local form landed 2026-10-10) is subsumed: its faces are the region's faces, refined uniformly. Corpus: triage §"2026-10-14 (Phase 1c)". Pre-2026-10-14 State line follows for the record. **State:** DELEGATED (re-graded 2026-10-14; A15.7 — never signed; the paper's LOCAL form landed 2026-10-10 for P0031, spec `yang_45_boundary_point_domain_certificate.md` §8) — formerly PERMANENT (deliberate; the local splice is an efficiency
increment with no correctness customer). Live successor of the HISTORICAL D4.

**Amendment 2027-01-01 (design review 2027-01-01 D2): the refinement unit
survives a rebuild that has nothing to override.**
`BRep::rebuilt_with_all_overrides_and_constraints` returned
`from_topology(..)` when the composed overrides were empty, which reset
`face_refine`; the driver rebuilds BOTH operands whenever either has
overrides, so a §4.5.2 rung could run one operand at its natural density
while the loop believed it refined. Loud, not wrong: the rung's failure set
did not shrink and the loop went on to its ceiling. The empty case now
carries `face_refine` like the other. Pin:
`s452_face_refine::a_rebuild_with_no_overrides_keeps_the_refinement` (red
without the fix). Corpus 359C / 0W / 10E / 5EE / 0T, no case changing
category.

### N64 — §4.5.5 applied one dimension down: edge-in-plane identification + conformity (2026-09-27, P0001)

**Paper:** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:717-731`) — "our
discretization method does not maintain coplanarity in triangle meshes because
of floating-point error … it is necessary to check coplanar planes and perform
2D Boolean operations before mesh discretizations … identical meshes are
generated for both models in this part … The common part and the other two
parts share identical sampling points on their boundaries." The section
addresses coplanar planar FACE pairs; it says nothing about an EDGE of one
model lying in a face of the other.

**Implementation:** `stage0::edge_in_plane` (spec
`specs/yang_455_edge_in_plane_conformity.md`). Arm 1, before the §4.3.3
generator tangency and Stage 0: a vertex of X within `band/100`
(`band = max(TAU_MODEL, scale·TAU_WORK)`, the #178 coincidence line) of a
planar all-line face of Y that it interacts with is moved onto the plane
(least-norm over every matched plane); vertices of a Stage-0 cross-pair face
are Stage 0's and stay put. Arm 2, in the P3a scope gate: for each X edge with
both endpoints on the line, the crossings with Y's loop edges are minted once
and inserted into every per-loop copy of both crossed edges, an endpoint
inside the face becomes an interior Steiner point, and each inside sub-segment
becomes an interior constraint of the face's CDT (`FaceConstraints` →
`cdt_with_interior_constraints`), so the arrangement sees one edge shared by
identity.

**Why it is the paper's rule and not a band:** the anchored defect (P0001: a
needle star's tip edge authored 4e-15 below the octagon's cap plane, running
inside the cap) is exactly the sentence quoted above — the exact arrangement
faithfully built the 4e-15-wide wedge between the tilted edge and the plane
and kept it. Measured on the exactly-coplanar control: CORRECT in 8 of 9 rigid
motions and non-2-manifold in the ninth; the femto-off original flips CORRECT
in 4 of 6 rigid motions. Rounding luck in both directions on oblique planes,
so the shared-segment conformity (not exact coplanarity) is the remedy — the
same remedy §4.5.5 prescribes for faces.

**State:** EXTENSION, PERMANENT-proposed pending user sign-off. Fail-closed
scope (probe-counted, status quo): corner contacts within `TAU_MODEL·(1+scale)`
of a loop vertex or the edge's endpoints, endpoints on the face boundary,
collinear contact with a loop edge, curved-bounded or non-planar partner
faces, any Stage-0 interaction (the override rebuild does not thread through
Stage 0's re-tessellations — the M8 incr-15 trap). No #178-style STOP for the
`(band/100, band]` window is added: the population is unmeasured
(`YANG_EDGE_IN_PLANE_PROBE=1` reports it).

**Amendment (2026-11-13): arm 2 has a measured customer, and it is not in
the corpus.** The ablation of `specs/yang_paper_path.md` switched arm 2 off
and saw nothing move: no corpus output, no verdict on prospector seed 6, no
test in the fast tier. On that evidence its deletion was proposed and the
owner agreed. A rigid-motion sweep of the anchoring pair, run before the
deletion landed, says otherwise: of 640 motions of the P0001 octagon and star
(eight axes, forty angles, the tip authored femto-off and authored exact),
68 stop with `NonManifoldOutput` when arm 2 is off and none when it is on.
Every failure is a typed error; none is a wrong body. This is the rounding
luck the 2026-09-27 experiment above measured at 1 in 9, and arm 1 does not
remove it, because an oblique plane cannot hold the identified edge exactly.
Arm 2 stays. Pin: `s455_rigid_motions_all_union_at_the_control_volume`
(320 of the 640). The owner ruled on 2026-11-14: keep arm 2. **State
unchanged:** PROPOSED, both arms. The ruling keeps the code; it is not the
prose sign-off that the §4.5.5 reading (an edge in a plane, one dimension
down) still needs. What the measurement adds to that request: without the
shared segment, about one orientation in ten of an edge lying in a partner
face fails loudly.

## Remediation priority (OPEN + DELEGATED set)

1. **N2** — §4.4.1 mesh-updating + §4.5.2 local refinement (epic #169). Case-first: wire machinery only against a confirmed-diagnosis customer (#137 grazing corner is the first validated one; the non-2-manifold bucket was refuted as a re-CDT target — see the journal).
2. **N6** — §4.5.4 illegal-self-intersection detection/removal (roadmap M8 milestone; currently loud-gated by `check_watertight_2manifold`).
3. **The DELEGATED set, in the order of the 2026-10-14 directive §4** — N5 (curved Stage 1 → OPEN for curved faces), N29 (the §4.5.3 victim rule), N47/N55/N56 (collapse requires containment, never the model band alone), N62, N27, N64, then the thirty-eight unledgered conversions. Each is re-adjudicated when touched: resolve to the paper, or write the case and ask for a rationale signature (prose, not a menu).

Capability milestones (not deviations) are ordered in `docs/yang_functional_roadmap.md`: M8 coplanar residue (#130), M5 degree-4 SSI, KV6 revolve tail, #137 epic. The pre-rewrite D-series priority list is obsolete (archived above).

---

## How to add a new deviation entry

When you discover a divergence during work:

1. Add an entry with: code location, paper section, current behavior, paper prescription, architectural consequence, remediation options — and a `**State:**` line (OPEN with tracked remediation, or PERMANENT-proposed pending user sign-off).
2. Cite paper line numbers from `refs/text/*.txt`.
3. Update the Status index table and the OPEN count.
4. Flag it at the TOP of your next message to the user; halt the affected investigation (the deviation IS the bug).
5. Diagnoses/refutations that create no standing divergence go to session memory, not this ledger (see the journal section note).

## How to sign off on a deviation (user)

Append to the entry:

```
**Sign-off:** approved by <name>, <date>, rationale: <text>. Tracking issue / future remediation: <link or note>.
```

and set `**State:** PERMANENT`. **One route exists** (amended 2026-10-14, governance A15.7):

1. **User signature with a rationale** — required for every PERMANENT entry. The agent asks in prose: the deviation, the paper's prescription with a `refs/text/*.txt` line cite, one recommendation, and the question "do you accept this divergence, and why?". If the user delegates ("no opinion", "I don't care"), record the answer verbatim and set `**State:** DELEGATED` — never PERMANENT. A DELEGATED entry is OPEN debt and is re-adjudicated when its mechanism is next touched.
2. ~~**P5 solo-operator convention**~~ — withdrawn as a sign-off route 2026-10-14. A shipped fix may still self-certify as SAFE under P5 (mutation-tested red/green oracles AND a full-assay run with 0 WRONG and no CORRECT regressions), and the entry records that. Safety is not faithfulness: such an entry enters as OPEN (remediation named) or PROPOSED (the case for keeping it written out) and waits for route 1.

## How to mark a deviation resolved

1. Set `**State:** RESOLVED (<date>, commit <sha>)` and move the entry to the RESOLVED section.
2. Update the Status index row and decrement the OPEN count.
3. Un-quarantine any tests gated on it in the same PR.

### N65 — §4.3.3 Case-IV verdict judged the edge, not the vertex's own solution (found and fixed 2026-09-27, P0002)

**Paper:** §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:518-537`): "if
there is no solution in one of the two parametric domains, we regard it as a
solving failure and rule out the aforementioned Case IV". The clause is about
the solution the optimization produced for a given intersection point.

**Implementation gap:** inc-2 (`stage4_phantom::classify_claims`) called a
pierce claim PHANTOM iff every shared LineSegment edge's exact roots lie
strictly outside the segment — a property of the EDGE. P0002's star tip line
meets the cylinder twice, once inside the cut (a real junction) and once
beyond the cut's end cap; the relocated corner of the mesh-minted Case-IV
loop sat on the far root and was judged VALID by the near one, so the loop
was MIXED and never certified.

**Fix:** the claim is judged on the vertex's OWN root — the nearest exact
root to its post-relocation position — with roots of one point reached
through two edge records identified at f64 noise (`own_root_verdict`).
Certified now, the existing §4.5.2 ladder converts P0002 in one rung.
Corpus: one category move, zero detail moves (spec §9.1).

### N66 — Boundary-point relocations accepted exact roots outside their face's domain (found and fixed 2026-09-28, P0003)

**Amendment (2026-10-16) — the loop's ceiling is LOUD (user sign-off).**
The paper repeats §4.5.2 refinement "until all the failures are resolved"
(`:309-312`, `:667-668`) and says nothing about a ceiling; the inventory
policy below ("the natural output stands and the fires are inventoried")
and the loop's adoption of "the first watertight refined body" were our
choice, and the paper-ordered matrix (`docs/audits/yang_2025_audit.md`
F-1) found they let a body the pipeline had itself certified as failing
ship. **User sign-off 2026-10-16, in prose: "yes, stop loudly at the
ceiling".** `refine_loop` (`boolean.rs:626`) now adopts only a run whose
failure set is EMPTY; a natural body whose failures survive the loop
becomes `YangError::RefinementExhausted { sites, summary }`, and a natural
STOP stands. The STOP's detail names the trigger counts and the first
site's faces.

*(2026-10-18, ledger N96: the certificate read a curved crease as its
whole conic, so false off-arc fires sat among the T2 rows below and never
cleared. Bounded by the arc, P0005, P0020 and R0070 are CORRECT: P0020's
fires were all off-arc; P0005's and R0070's real in-arc fires clear in the
loop once the false ones are gone.)*

Measured (release, 8 jobs, 900 s): **350C / 0W / 19E / 5EE / 0T over
374** against 358C, eight moves, every one a recorded failure that used
to leave silently:
- four on surviving T2 boundary-domain fires (P0005 ×6, P0020 ×4,
  R0049 ×1, R0070 ×81). These are the gear-operand family §7 of the
  certificate spec names; R0003, R0004 and R0032, also named there, now
  clear inside the loop and hold;
- two on surviving T6 missed intersections: F0067 ×4, F0064 ×2 plus two
  T2. These are disjoint triangles 2.0e-7 and 3.3e-7 apart whose exact
  surfaces cross;
- two whose natural STOP (`RelocationCrossedCarrierVertex`) had been
  masked by a refined body that still had failures (P0015, P0029).

Three ERROR rows changed text towards their cause. P0056 and P0061 had
shipped yang bodies with T3 illegal intersections, and kernel-v2 had
rejected them as a cylinder-loop or CDT ring error. P0045's adopted refined
body had failed kernel-v2's torus UV-CDT; its natural STOP
(`OffCurveBeyondChordBand`) now stands.

The eight are a worklist, not regressions to chase back: each names a
failure site the loop could not clear (the §4.5.2 locality gaps, matrix
M-1, and the §4.5.1 interior half, M-2, are the paper mechanisms they
point at).

**Paper:** §4.5 (`refs/text/yang2025_hybrid_boolean.txt:656-659`): "we
collect the point pairs that cannot converge to a distance of 0 within
their domains"; §4.5.1 (`:635-657`, Fig. 13) excludes "the boundary points
that glide along the boundary curves" from the first strategy — "for other
cases, we apply the second strategy", §4.5.2 local refinement; §4.5.1's
own words for the defect (`:680-683`): "a full step length that takes the
point to a position p1 outside the surface S2 where the point is initially
located".

**Implementation gap:** a mesh vertex that is one operand's MODEL EDGE
crossing the other operand's face is relocated to the exact root of
(edge curve ∩ face surface) — the seeded triple Newton for a line × torus
(`relocate_onto_implicit_triple`), the nearest closed-form root for a
circle × plane (`circle_plane_nearest_root`, `stage4_boundary_curve.rs:536`) — on the EXTENDED surfaces,
with a displacement corridor as the only acceptance. No arm asked whether
the root lies on the bounded face. P0003: B's end-cap rim crossing A's
lateral face landed 9.9e-4 above the boss's top cap (past the lateral
face's top edge); A's top edge crossing B's torus landed 1.27° inside the
revolve's open wedge (past the torus rim). Neither the §4-I9 carrier-domain
check (needs the crossed corner as a still mesh vertex on the travel
segment) nor the §3t crease certificate (conic triple arm only; circle
creases of cylinder/cone pairs only) could see either. `YANG_CHORD_REFINE`
2×/4×/8×/16× all SUPPORTED_CORRECT — a resolution deficit with its trigger
missing.

**Fix:** `boundary_domain_postcondition` (`stage4_correct.rs:6991`) at the end of
Stage 4, for every moved vertex against every face its attributed triangles
carry: the face's creases come from the operand's B-Rep EDGES
(`CreaseIndex::build`, `stage4_boundary_curve.rs:1190` — line creases between planes and torus × plane rims
included, which the surface-pair reconstruction could not name), each with a
DIVIDER plane and an EXTENT (`crease_divider`, `:1287`); the certificate
(`boundary_crease_crossed`, `:1375`) is the §3t sign test plus the extent test (the
step's crossing of the divider must lie on the crease within the step's own
length + band — the line vocabulary is safe on a non-convex face, the circle
vocabulary safe on a torus whose cap plane cuts the tube twice). The fires are
RECORDED and the op-level ladder (`refine_452_domain` — DELETED 2026-10-14, Phase 1c; now `boolean::refine_loop`, `boolean.rs:626`, see the amendment above) re-runs the op at
d_ε/2, d_ε/4, adopting a rung that emits watertight with NO fire — P0003
converges at d_ε/2; otherwise the natural output stands and the fires are
inventoried (`YANG_S45_BOUNDARY_DOMAIN_LOG`). The hard STOP (`stop` mode)
is the A/B measurement knob only: it converts R0003 (42 fires), R0004,
R0032, R0049, R0070 — many-facet gear operands whose sub-chord facet
creases the ladder cannot reach, the §4.5.1 corridor family — from CORRECT
to ERROR for a defect they survive (spec §7), the §3t verdict restated.
Not a band: sign at evaluation precision, extent at the step's own reach.
Unit pins `tests_unit/s45_boundary_domain.rs` (7). Corpus: spec §7.


---

## N67 — the §4.5.2 ladder's under-resolution certificate vetoed its own budget

**State: RESOLVED (2026-10-03, P0015).**

**Paper:** §4.5 / §4.5.2, `refs/text/yang2025_hybrid_boolean.txt:659-670`.
The refinement loop is iterative and unconditional: *"The above procedures
are repeated if optimization failure persists. The algorithm is guaranteed to
terminate since the mesh intersections converge to the spline surface
intersections under refinement."* No rung is skipped on a prediction about
how fine the mesh will need to be.

**Divergence (2026-09-18 → 2026-10-03).** `refine_452_rounds_for` read the
under-resolution certificate's demand — `max over fires of d_ε(far) /
|d_far(q)|`, the inequality that says when the far mesh can place a crossed
corner — as a futility proof. A demand at or past the ceiling
(`REFINE_452_MAX_FACTOR = 64`) returned an EMPTY rung list, so the op ran no
refinement at all and its Stage-4 STOP stood by construction. The skip of
rungs BELOW an in-budget demand was, and remains, a measured economy (spec
§8.3); the ceiling clause was a wall wearing a budget's clothes.

**Refuted by measurement (P0015, release, `YANG_452_ROUNDS=2,4,8,16,32,64
YANG_452_PROBE=1`).** Demand 159.3736669947812; the re-measured demand is
exactly `demand / f` at every rung (79.69 / 39.84 / 19.92 / 9.96) because
`|d_far(q)|` is a property of the corner and is refinement-invariant; and the
op CONVERGED at `d_ε/32` — 626 operand triangles, 5310 output, 0 unpaired, 0
improper, adopted — while the certificate still called the tightest corner
9.96× under-resolved. The inequality is SUFFICIENT for placing one corner,
never NECESSARY for a watertight 2-manifold output, because the §4.5.1
corridor and the §4.4.1 mesh update repair the rest once the mesh is fine
enough. On P0015 the three fires that set the 159 demand are exactly the
three the §4.5.1 planner already resolves as `Transit`, while the three that
decline `NoRealCandidate` demand only 16.5 and 27.6.

**Resolution.** `refine_452_full_budget()`: a demand the ceiling cannot reach
narrows nothing, so the ladder is the whole doubling budget
`[2, 4, 8, 16, 32, 64]`. The Q3 guard shell is unchanged — adoption still
requires `unpaired == 0`, the strict-decrease monitor still aborts a
non-improving ladder, and every downstream gate applies. Not a band: no
threshold moved and no acceptance widened. Blast radius is the bucket that
previously ran zero rungs and therefore always errored; no
SUPPORTED_CORRECT case can be in it.

P0015 ERROR → SUPPORTED_CORRECT (5.8 s → 16.2 s), with its un-minimized
lineage and the seed-2 index-169 auto-union row that carried the same error
text. Unit pins `tests_unit/s452_under_resolution_ladder.rs`
(`demand_beyond_the_ceiling_still_runs_the_budget`,
`the_re_measured_demand_is_the_natural_demand_over_the_rung`), RED→GREEN and
mutation-checked. Spec `specs/yang_452_local_refinement.md` §10; §10.5
records the remaining open question about the in-budget skip.

**Amended 2026-10-25 (user-signed: "i am open to a slow and correct kernel.
once it is correct we can create optimized deviations"). The loop no longer
ends on a repeated failure set, and its ceiling is density 16.** The same
lesson recurred inside the one §4.5.2 loop (`boolean::refine_loop`), in two of
its own rules. Neither rule has a paper row; the paper's loop is "repeated if
optimization failure persists" and terminates by convergence (`:665-670`).

- **The signature-repeat convergence monitor** (spec
  `yang_452_refinement_loop.md` §6.0.1, Phase 1c) read an identical failure
  set after a doubling as "the observable negation" of convergence, and ended
  the loop on the second return. P0056 refutes it. Its nine sites
  (BoundaryDomainFire ×2, IllegalIntersection ×7) come from a real corner
  `q = P1 ∩ P2 ∩ Pc`. That corner lies 0.727 inside an r = 3600 cutter rim,
  inside the rim's chord sag. The un-minimized lineage `X00000005-00059`
  fails the same way. The set reads 9 / 9 / 9 at ×2 / ×4 / ×8 and 0 at ×16:
  a STEP function of density, flat until the sagitta drops below the
  corner's clearance. The monitor stopped the loop at ×4. **Deleted.**
- **`FACE_REFINE_MAX = 8`** (three doublings, the old d_ε/64) was one
  doubling short for P0056 and F0067. F0067 reads 5 / 5 / 3 at ×2 / ×4 / ×8
  and needs both changes. **Raised to 16.** It stays a ceiling: a loop that
  reaches it with failures left STOPs LOUDLY as `RefinementExhausted` (the
  N66 amendment, unchanged). `REFINE_LOOP_ITER_CAP = 8` is unchanged, and
  four doublings fit inside it.

What the monitor bought was cost, not correctness. With it gone, P0026's
minted tangency, the gear inventories and F0064 pay the full budget before
they STOP. Experiment corpus (monitor off, ceiling 16; release, 8 jobs,
900 s): 360C / 0W / 9E / 5EE / 0T. F0067 / P0056 / P0061 ERROR → CORRECT,
with zero regressions and zero detail drift. CPU: F0067 213.5 → 585.6 s,
P0061 14.5 → 104.8 s, F0064 45.0 → 134.1 s (still ERROR), P0026
0.8 → 6.7 s. Per the user's direction, a cheaper loop is a future recorded
deviation, measured against this correct one; it does not come back as an
early-stop guess. Pins:
`tests_unit/s452_under_resolution_ladder.rs::p0015_s_demand_past_the_first_rung_cap_starts_at_the_cap`
(the first rung's cap, 16; the 2026-12-22 amendment below raises the loop's
ceiling to 64) and the smoke pins P0056 / P0061 → SupportedCorrect.
Landing corpus (release, 8 jobs, 900 s, wall 930.9 s): **360C / 0W / 9E /
5EE / 0T**, the same three moves as the experiment and zero detail drift
against it. F0067 took 672.2 s CPU (75 % of the case budget), P0061 103.9 s,
F0064 135.4 s, P0026 8.3 s.

**Amended 2026-12-22: the loop's ceiling is density 64; the certificate's
first rung stays capped at 16.** The lesson recurred a third time. Three
customers were stopped by `FACE_REFINE_MAX = 16` and by nothing else, each a
step function of density that clears one or two doublings later
(`specs/yang_f3_i2_case_iv_filter.md` §2, §4):

- **C0117 under a rigid motion** (a 1e-4 coaxial tube wall at r = 0.5): 36 /
  72 / 144 / 288 / 160 failures at ×1 … ×16, none at ×32, in four of four
  motions. Each adopted body has the unmoved body's exact volume to 12
  digits (6.2825569886e-4).
- **The 1e-5 coaxial wall** (`kernel-v2/tests/s434_typed_rim_seam_mint.rs`):
  36 / 72 / 144 / 288 / 576 / 1,152, none at ×64, where the boss's sag
  (6.0e-6) is under the wall. 39 s, 0.5 GB.
- **F0064**, the corpus's one open actionable ERROR row: adopted at ×64,
  SUPPORTED_CORRECT, one body of χ = 5 with the exact volume its rotated
  builds already had (2.672882161029e-1). 446 s alone (564 s inside the 12-job corpus run) CPU against 36 s
  for the stop; 3.1 GB.

`FACE_REFINE_MAX` is 64 (six doublings). `density_for_demand` is capped at a
constant of its own, `FIRST_RUNG_MAX = 16`: a certificate is sufficient for
one corner and never necessary for a closed result, so it does not skip
rungs it was never measured on, and every build that adopts at or below ×16
takes the path it took before. It stays a ceiling, and loud (N66). The
number is a resource bound: the cases that never converge pay the whole
climb, and at ×64 the worst measured peak is 1.8 GB (C0109; C0107 1.4 GB,
P0026 1.0 GB, 26–41 s each), inside the wasm32 address space, while at ×128
the same cases reach 3.8–5.4 GB and convert nothing more. The locality of
§4.5.2 (N62, roadmap F3 item L3) is what makes a deeper climb cheap; the
ceiling is revisited with it.

Measured (release, 900 s): corpus **360C / 0W / 9E / 5EE / 0T**, F0064 ERROR → CORRECT and
no other case moved. Rigid-motion sweep, ceiling 16 against 64 from one
tree, 374 cases: 8 of 1,870 lines differ, all of them these two
cases (C0117 motions 0–3 ERR → OK; F0064 unmoved ERR → OK, so its motions
0–2 read OK where they read DIFF against a failed reference; its motion 3
stays loud). 1,385 OK / 102 ERR / 9 DIFF → 1,392 / 98 / 6. R0025's four
moved builds cost 2,600 s of CPU between them at either ceiling and are
identical: a stack read early in the first is in the T6 near-miss
traversal (`shell_contact::pieces_cross_point`) on its revolve cut, a cost
this change does not touch. Always-on harness 689 / 0; rewrite tier pass.
Cost in the debug suites, read after the push: a test whose build ends in
a loud stop now refines two rungs further. CI's crate-suite job took 115
minutes on the same kernel content against 76 before (limit 150); by test
binary the growth that is the ceiling's is `n2_rim_mint_adversary` 30 →
490 s, `yr14_through_hole` 276 → 498 s, `s434_typed_rim_seam_mint` 190 →
325 s (the restated pin) and `yr21_adversary` 60 → 121 s, about 12
minutes; the rest of that run was a slower runner (every long binary took
1.3–1.6× its earlier time). The local rewrite tier is about 2,800 s.
Pins: `tests_unit/s452_under_resolution_ladder.rs`
(`p0015_s_demand_past_the_first_rung_cap_starts_at_the_cap`,
`the_loop_s_ceiling_is_two_doublings_past_the_first_rung_cap`) and
`s434_typed_rim_seam_mint.rs::a_1e5_coaxial_wall_assembles_at_the_loops_sixth_doubling`
(restated from its loud form).

**Sign-off:** the owner's direction of 2026-10-25 ("slow and correct …
optimized deviations" later) covers a ceiling that trades a correct result
for cost. The number 64 and the wasm32 reason for it are mine and are put
to the owner (2026-12-22).

## N70 — the arrangement's LPI pencil at a near-on-plane operand vertex had no reconciliation (P0014)

**State: RESOLVED (2026-10-03, P0014).**

**Paper:** §4.4.1, `refs/text/yang2025_hybrid_boolean.txt:560-566` (Fig-11:
split the constrained edge at `q`; *"If an endpoint p of the split edge is too
close to q, we merge p with q … to improve the mesh quality"*) and the §4.5.5
Stage-0 reconciliation principle (identical meshes on shared geometry before
the mesh boolean). The paper's pipeline assumes the mesh handed to §4.4.1
carries one vertex per geometric point; it has no case for a mesh that carries
six.

**Divergence.** Nothing in the pipeline could fuse an arrangement vertex
cluster that is coincident in f64 but EXACTLY distinct, when the cluster is
incident to a curved face. The I6 weld's near-aware path is gated on planarity
(all-planar since KV10, per-vertex planar since KV15) because curved operands
legitimately carry structurally-distinct near-coincidences at ruling-line /
tangency junctions; its curved fallback is bit-exact. (3c) §4.4.1(b)'s
degeneracy detector is the triangle AREA, so a NEEDLE (two coincident verts, a
far third) is never a candidate. (3b′)'s N47 weld is restricted to
`moved`×`moved`, deliberately, so that it never touches un-relocated
arrangement geometry — and that comment already named the orphaned population:
*"un-relocated arrangement verts needing the Stage-0 fix"* (R0012 / R0098).

**Measured mechanism (P0014, `convex5:boss gear10:rev-cut`,
`CHERCHI_VERT_PROVENANCE=1e-12`).** A Stage-1 tessellation vertex on the gear's
cone flank lies on the boss plane to within 2.73e-13 at coordinate scale 651
(relative 4.2e-16, ≈ 2 ULP) but not exactly, so the exact arrangement mints one
LPI per incident mesh edge — `line[B#8119→B#8153]`, `line[B#8187→B#8153]`,
`line[B#8153→B#8188]`, `line[B#8153→B#8154]`, `line[B#8153→B#8120]`, all
piercing `plane[A#1,A#0,A#7]` — and emits the vertex too (`EXPLICIT B#8153`).
Six output vertices, one point. Every triangle using two of them is a needle;
the §4.4.1(a) unzip then split a long edge at `t ≈ 1` and produced the mirror
needle, leaving two degenerates that are the same triple with opposite
windings, on which neither Fig-11(a) arm is defined — the loud
`degenerate_no_longedge` / `LocalRefinementRequired` STOP (sentinel vertex
`u32::MAX`, `under_resolution: None`).

The multiplicity is NOT a port bug: every pair's exact separation is non-zero
(`d_exact` 2.822e-13 … 7.410e-15, rationals from the soup's own
`VertexCoords`), so an exact de-duplicator — ours or the C++ reference — must
emit them all.

**Resolution.** Split the decision along the knowledge boundary.
`cherchi-rs` records the EXACT, tolerance-free half:
`LabeledArrangement::lpi_through_vertex`, every emitted LPI paired with each
endpoint of its generating line that is itself an emitted explicit vertex (the
per-VERTEX analog of `source` and `intersection_edges`, with the same "may be
empty from a producer that does not track it" contract). `yang-rs`'s
`boolean()` step (2b) applies the band it already owns — the unchanged per-pair
KV10 rounding band `TAU_WORK·(1+max|coord|)` — and welds the pencil onto the
explicit operand vertex's root. No threshold moved; no acceptance widened; the
generic case records pairs and welds none.

The exact membership is what makes it safe where the blanket near-weld is not:
the preserved curved near-coincidences are generated by different surfaces and
never stand in the relation "this LPI's own generating line ends at that
vertex". It is also not the reverted hazard — the M8 holed-disc increment-3
revert (R0091, Euler → −4 at micro model scale) was an ABSOLUTE
`MIN_FEATURE_SIZE` criterion applied globally in Stage 4, and its own recorded
exit condition was that a twin merge must be scale-aware or live at the
producer. This is both.

P0014 ERROR → SUPPORTED_CORRECT (28.4 s → 7.9 s), meta adjudicated
(`boundary_chi` 2 / 1 component / 1 body on all eight lattice rungs;
`expected_volume` 2.701028e8 ± 7e-3 from the two finest rungs; the kernel reads
2.702750856e8, rel +6.38e-4) and `derived_meta` cleared. Pins:
`cherchi-rs/src/labeling/native.rs`
(`lpi_pencil_through_a_near_plane_vertex_is_recorded`,
`a_generic_transversal_pair_records_no_sub_band_pencil`) and
`yang-rs/src/tests_unit/p0014_lpi_pencil_weld.rs` (five cases), RED→GREEN and
mutation-checked in four directions. Spec
`specs/yang_p0014_arrangement_lpi_pencil_weld.md`; §5 records the TPI-pencil
and `t ≈ 0|1`-refusal residue, left loud with zero customers.

---

## N71 — the developable-patch winding was measured on chart CHORDS, not on the boundary curves (P0017/P0018)

**State: RESOLVED (2026-10-03, P0017/P0018).**

**Paper:** §4.1 (`refs/text/yang2025_hybrid_boolean.txt`) — a trimmed
surface's tessellation is the triangulation of its PARAMETRIC DOMAIN, and that
domain is bounded by the images of its boundary curves. Nothing in the paper
licenses replacing a boundary curve by the chord between its endpoints when
deciding which side of the boundary the domain lies on.

**Divergence.** `kernel_v2::validate::faces::validate_cylinder_patch` and its
cone twin `validate_cone_patch` decide a bounded patch's material sense from
the signed area of a shoelace over the loop's VERTICES in the unrolled
`(θ, h)` / developed `(θ, τ)` chart — one chart point per half-edge, every
edge implicitly a straight chart segment. Four of the six `Curve` variants a
boolean-output patch can carry have chart images that are NOT straight
(`EllipseArc`, `HyperbolaArc`, `SurfacePair`, and an off-axis `Arc`), and the
chart bulge is unbounded relative to the patch's own width. When the bulge
exceeds it, the chord shoelace returns the OPPOSITE sign and the postcondition
rejects a CORRECT face — `CurvedGeometryMismatch { reason: "bounded cylinder
patch must have exactly one material-CCW loop" }` and its cone wording.

The planar arm never had this gap: `geom::planar_loop_signed_area` takes the
ring points AND the curves and adds each arc's exact circular-segment area, so
"a ring winds CW about the face normal: exact area < 0" is exact there. The
developable arms were the only orientation rule in the crate measured on
chords.

**Measured (P0018, the cylinder arm).** `FaceId(27)`, radius 89,
`axis_point = [-235, 130, 88]`, axis `+x̂`, `reversed = false` (so
`sense = +1`), ONE loop, `wrap = 0`. Its eight boundary vertices sit at chart
`(θ, h)` = `(0, 147.874)`, `(0.859, 147.874)`, `(0.830, 147.293)`,
`(0.744, 145.883)`, `(0.587, 144.296)`, `(0.429, 143.791)`,
`(0.212, 144.761)`, `(0.029, 147.293)` — one `EllipseArc` from the first to
the second, then seven `LineSegment` chords back. The chord shoelace is
**−4.575297817481767** (CW ⇒ a hole ⇒ `positive = 0` ⇒ the STOP). But the
ellipse is the oblique section of that cylinder by a plane through
`(114.02162587571001, 130, 88)` with normal
`(0.3732147969789698, −0.9277449624309184, 0)`, whose chart image is exactly
`h(θ) = 349.0216 − 221.2497·cos(θ − 0.42957)`: it reaches **127.77** at
θ = 0.4296, twenty chart units BELOW both of its own endpoints and sixteen
below the lowest point of the return polyline. The arc is the region's LOWER
boundary traversed left-to-right and the polyline its UPPER boundary
right-to-left — counter-clockwise, material. On the canonical chart polygon
the same loop measures **+18.30465761273355** and the face is accepted;
P0018 reads `SUPPORTED_CORRECT`.

**Measured (P0017, the cone arm).** `FaceId(28)`, `half_angle = 0.8757228702119423`,
`reversed = true` (`sense = −1`), ONE loop of three edges — a constant-τ `Arc`
and two cylinder×cone `SurfacePair` branches — spanning Δθ = 0.30 over
τ ∈ [3.6064e-4, 3.6537e-4]. Chord shoelace **−6.722980363191853e-7**, canonical
chart **+7.175427296555491e-8**: the chord polygon gets both the sign AND the
magnitude wrong (≈ 9× too large) on a sliver this thin. The cut's nine other
cone-band remnants (`FaceId(22..27, 29)`) were all positive under both
measures, as were the ten bands of the first boolean — the defect is specific
to the sliver, which is why a 310-CORRECT corpus never surfaced it.

**Both arms, one rule (the twin lesson).** The two walls are the same
postcondition written twice, and a one-sided fix would have silenced only the
case that happened to be promoted. `developable_chart_edge_samples`
(`crates/kernel-v2/src/validate/faces.rs`) is shared by both: given the
half-edge and the caller's own `u_p` / `theta_p` / `delta` (never re-derived,
so the net-winding analysis is byte-identical), it returns the edge's interior
chart points in walk order using the SAME per-kind samplers
`tessellate/developable.rs` pass 1 uses, at the canonical chord density
`tessellate::RENDER_CHORD_TOLERANCE_REL` — so the winding is read off the very
polygon the render CDT triangulates. A `LineSegment` contributes nothing (a
chord is a straight chart segment in both places); `Curve::Circle` stays
unreachable and loud. `mean_h` keeps reading loop VERTICES only, so the band
and apex-cap rules do not move.

**Residue.** (a) The quartic `SurfacePair` chart image has no closed form, so
this is the canonical chart polygon, not an exact integral as in the planar
arm. The conic arms DO have closed forms — `h(θ) = C − A·cos(θ − φ)` for a
plane∩cylinder ellipse, `τ(θ) = D/(n·â + tanα·B·cos(θ − φ))` for a plane∩cone
section, both exactly integrable — and promoting those two to exact bulge
areas is the open refinement. (b) P0017 is only HALF converted: with the
postcondition passing, the same 7.175e-8-area chart sliver reaches the render
tessellator and is declined there — `TessellationFailed { reason: "ring
rejected by CDT (degenerate/self-intersecting)" }`, N68's family (P0013). That
is an UNMASKED LATENT, not a regression: validation used to STOP before
tessellation ran, and P0017's own ×1e3 scale judgement already read a CDT ring
reject.

**Pins.** The corpus pair carries the rule end to end:
`P0018` → `Category::SupportedCorrect`, adjudicated by the exact-membership
lattice (one body, TWO shells — the non-convex cut severs a 4.298e3 speck —
χ = 4, 1024-cell mean volume 6.738844e6 ± 3e-3; the kernel reads
6.734419240e6, rel −6.57e-4 = the inscribed-mesh chord deficit on its
radius-89/radius-100 cylinders), mutation-checked in three directions
(`expected_solid_count` 1→99 ⇒ `solid count: 1 bodies (meta expects 99)`;
`expected_volume_tol_rel` 3e-3→1e-9 ⇒ `expected_volume: 6.734419240e6 vs
expected 6.738844000e6 (rel tol 1.0e-9)`; `euler_target` 4→2 ⇒
`mesh_euler_characteristic: V(3731) − E(11150) + F(7423) = 4 (expected 2 for
2 shell(s))`). `P0017` stays an ERROR pin on its new, later wall. Both rows
are in `smoke_corpus_boundary_categories`. Diagnostic probes
`KV2_CYLPATCH_PROBE` / the new `KV2_CONEPATCH_PROBE` now dump the per-loop
wrap / `mean_h` / `area2` for EVERY developable patch and at the material-CCW
wall, not only at the wrapping-count wall.
## N73 — a cone band's rim traversal was underivable at the output gate, though two validators already state the rule (P0019)

**State: RESOLVED (2026-10-03, P0019) for the sense derivation; the rim-cycle
anchoring it unmasked is tracked as the open step in the P0019 row of
`docs/yang_tail_triage.md`.**

**Paper.** §4.4.2 "B-Rep Booleans" says the output is "restored as a collection
of parameter surfaces and their boundary curves in the parametric domain", the
boundary curves "collected and mapped back to the parametric surfaces by
fitting the curve in the parametric domain", and the operation "finalized by
restoring the corresponding parametric surfaces and boundary curves of them"
(`refs/text/yang2025_hybrid_boolean.txt:574-605`) — each boundary curve's sense
comes from the patch it bounds, which the `d_ε` contract keeps authoritative
throughout (`:447-451`). Nothing there or in §4.5 makes a closed rim's
traversal readable only beside a PLANAR face, and a lathe body with no planar
cap anywhere is not a special case in the method.

**Divergence.** `from_yang_brep`'s full-circle sense derivation (`n_for`,
`crates/kernel-v2/src/boolean/from_yang.rs`) admitted exactly two witnesses:
`derive_planar`, a planar cap use whose plane normal agrees with the circle
axis, and `derive_curved`, the leaving-edge reading, whose surface match listed
only `FaceSurf::Cylinder` and `FaceSurf::Torus`. A **cone** fell into its
`_ => return None` and so could never be read at all; and a band in its ANNULAR
form (outer loop = one rim, inner loop = the other — how yang emits a surviving
untouched lathe band, the seam being representation gauge rather than boundary)
has no edge leaving the rim's anchor for that reading to use, since the loop IS
the single closed rim. `n_for`'s own `matches!` list had meanwhile grown to
`Cylinder | Cone | Torus | Sphere` for the partner-planar route (per
`specs/kv6d_sphere_revolve.md`), so the cone was already understood to be a
legitimate curved use — only the no-cap route never got its arm.

The rule was never missing from the repo, only from this site. It is stated and
ENFORCED twice: `validate_cone_face` ("each rim's traversal axis points TOWARD
the opposite rim for an outward (solid) frustum (`reversed == false`)") and
`validate_cylinder_face`, word for word; and it is the same law the SI5 STEP
ingest derives a rim's traversal from
(`specs/step_import_si5_exact_analytic_ingestion.md`, "Which way a rim circle
is traversed is derived, never read" — "on the lateral,
`validate_cylinder_face`/`validate_cone_face`'s rule … on the face across that
rim, the negation"). It needs nothing but the face's own two rim centres, which
the annular form supplies as readily as the seamed one.

P0019 measured it: a 5-vertex non-convex profile revolved about an external
axis is a genus-1 ring of five cone bands with NO planar cap, and the subtract
STOPped on the rim at z = 4.947118296366554e-1, r = 4.5827019552722414e-1,
whose two uses are an annular cone band (`reversed = false`) and a seamed cone
band (`reversed = true`). Derived by the stated rule the two come out exactly
opposite — `−ẑ` and `+ẑ`.

**Fix.** `derive_axis_band`, appended to `n_for`'s ladder after both existing
readings, so the change is purely additive: it answers only where the assembler
previously raised `InvalidBooleanOutput("full-circle edge sense is underivable
…")`, leaving every currently-passing output on its existing route (and where
both routes apply, a seamed cylinder or cone band, they read the same law from
the same `reversed` flag). It takes the opposite rim from the face's WHOLE rim
inventory, either loop, and declines loudly on three or more rims, on a rim
whose circle axis disagrees with the face axis, on coplanar rim planes, and on
the single-rim APEX cone form — whose rule is different ("toward the apex") and
which has no producer at this site yet. The SPHERE likewise keeps no arm here,
deliberately: `validate_sphere_face` is topology-agnostic by design and states
no rim-traversal rule, so there is none to propagate, and a sphere rim with no
cap use stays a loud wall rather than a guess.

Pins `crates/kernel-v2/tests/p0019_cone_rim_sense.rs` (a two-frustum "barrel",
the smallest closed solid whose rim's two uses are both cone bands).
Mutation-checked both ways: dropping the `FaceSurf::Cone` arm restores the
`underivable` text verbatim, and flipping the `reversed` sign fails as
`CurvedGeometryMismatch { face: FaceId(0), reason: "rim traversal axis
disagrees with the cone's material sense" }` — the validator's own sentence, so
a wrong derivation at this site cannot pass silently.

## N72 — the CONE arms never read the operand's Stage-1 chord budget back, at BOTH stages (P0016)

**State: RESOLVED (2026-10-03, P0016).**

**Paper.** §4.5's refinement contract is stated over `d_ε`, the discretization
bound itself ("Our discretization method ensures that the original surface is
within a distance tolerance `d_ε` from the mesh",
`refs/text/yang2025_hybrid_boolean.txt:447-451`); nothing in §4.1–§4.5 makes a
curved patch's chord guarantee conditional on that patch retaining a full
circular rim. §4.3.3 (`:518-537`) has exactly one disposition for a pair with
no solution — "if there is no solution in one of the two parametric domains,
we regard it as a solving failure and rule out the aforementioned Case IV
where the meshes detect intersections that do not exist between the surfaces"
— and that is a statement about a solve that RAN.

**Divergence.** `stage1_tessellate` sizes every curved chart against ONE
operand-level value, `operand_chord_budget` = `curved_chord_bound`, else
`ellipse_rim_chord_bound`, whose own comment there names it *"the operand's
chord budget as Stage 3/4 read it back"*. Two arms honored that contract:
Stage 3's `chord_tol_for_curved_owner` (with the KV14 ellipse/hyperbola rung
and the M5 K11 surface-pair rung) and Stage 4's `input_curved_chord_bound`.
Both CONE arms did not. `cone_chord_tol_for_owner` (Stage-3 selection band)
and `cone_chord_budget_from_owner` (Stage-4 cone+plane relocation budget) each
required a `Curve::Circle` rim — the N38 per-band source takes the band's
height from a rim circle's centre — and each called its absence a "producer
fault", returning a loud STOP.

A cone PATCH re-entering from a prior boolean has no such rim: its boundary is
the `cone ∩ plane` conics the first boolean left. So an operand the pipeline
produced itself, and tessellated against a budget it had, was refused a band.

**Measured mechanism (P0016, `convex4:boss convex4:rev-cut convex3:cut`).**
The failing op is the third (the triangle cut); its operand A is the output of
the square revolve-cut, which sweeps four cone bands about an axis 0.115 away.
A carries one `Surface::Cone` face whose rims are conics only — edge census
**2 ellipses + 6 hyperbolas + 10 segments, zero circles** — so
`cone_band_chord_bound` returned `None` and Stage 3 reported
`AmbiguousCurve { candidates: 0, matched: 0 }` on edge (6,13) before
`ssi_rs::intersect` was ever called. That text has FOUR producers and
`Display` labels all of them "Stage-3"; only two were covered by
`YANG_S3_AMBIG_PROBE`, and the first probe run of P0016 printed NOTHING —
which is itself what localized the STOP to one of the two unprobed sites. The
probe now covers all four.

Fixing the Stage-3 arm alone moved the STOP exactly one stage down to the
twin: `LocalRefinementRequired` at vertex 6, site `cone_ellipse_budget`
(`YANG_LRR_PROBE`). The §4.5.2 ladder could not reach it — `YANG_452_PROBE`
shows rungs `[2.0, 4.0]` taking the operand 20 → 20 → 22 triangles before
"BUDGET EXHAUSTED", because a missing band is not a resolution problem. One
defect, two error texts; a one-sided fix would only have silenced the twin.

**Resolution.** One single source, `owner_stage1_chord_budget`
(`stage1_tessellate/normals_chord_bounds.rs`): Stage 1's own ladder plus the
K11 pair rung that Stage 3's cylinder arm already read. Both cone arms
delegate to it when the band resolves no rim Circle of its own. The per-band
N38 bound still WINS wherever it resolves, so every circle-rimmed cone case is
byte-identical — the multi-band gear revolve N38 was written for included —
and `chord_tol_for_curved_owner`'s loud producer fault survives for an owner
with no curved rim of any kind (an all-planar body carries no chord error, so
inventing a band for it would be the `TAU_WORK` default P9/P10 forbid). No
threshold moved and no acceptance widened: the value read back is the sag the
operand's own tessellation carries, by construction.

P0016 ERROR → SUPPORTED_CORRECT (0.4 s → 0.8 s), meta adjudicated (two
components / `boundary_chi` 4 on all fourteen lattice rungs ⇒ `euler_target`
4 with `expected_shell_count` 2; `expected_volume` 4.860e-5 ± 1e-2 from the
six finest rungs, whose own spread is ±0.5 %; the kernel reads 4.876074e-5,
rel +3.3e-3; one body) and `derived_meta` cleared. Pins:
`yang-rs/src/tests_unit/n71_cone_band_readback.rs` (five cases), RED→GREEN and
mutation-checked one arm at a time. 29 sharers re-judged with zero moves;
C0109, the other open row carrying this error text, was probed and does NOT
share the locus (internally tangent spheres, centre distance 0.2 = 0.5 − 0.3,
where `ssi_rs::intersect` correctly returns nothing — the degenerate-tangency
vocabulary gap at the selector site, loud by design).


---

## N74 — Stage 6 emits a pinch's two SHEETS into ONE face, so the emitted B-Rep loop touches itself (P0020)

**State: OPEN as a capability, but **NO LONGER P0020's** — its corpus customer
was WITHDRAWN 2026-10-03 (night, later) when the structure was measured
instead of inferred. P0020's contact is a zero-area SLIT, not two sheets;
its real producer is **N78**, and it CONVERTS with N78's placement fix.
N74 keeps §0b as the remediation for a genuine two-region pinch and now has
**no corpus customer** (F0060's and C0058's pinches are tolerated downstream
and grade SUPPORTED_CORRECT).**

> **CORRECTION, 2026-10-03 (night, later) — measured, by the session asked to
> implement §0b for P0020.** The reading below that P0020 is §0b's case rests
> on "a loop that returns to one point bounds two closed regions meeting at a
> point". For P0020 that is FALSE, and the new census
> (`YANG_HOLED_DUP_PROBE`'s `[holed-dup-census]` line, which reports each
> coincident pair's two sub-loops with their EXACT doubled shoelace area)
> reads, verbatim:
>
> ```
> [holed-dup-census] face 0 loop 0 (n=468) coincident at indices 82 and 86: inner sub-loop 4 edges area2=0e0, outer sub-loop 464 edges area2=1.739557346968009e-2, globals (41, 43)
> [holed-dup-census] face 0 loop 0 (n=468) coincident at indices 83 and 85: inner sub-loop 2 edges area2=0e0, outer sub-loop 466 edges area2=1.7395573469680094e-2, globals (583, 584)
> ```
>
> (plus the mirrored pair at indices 92/96 and 93/95). Both inner sub-loops
> enclose **exactly zero** area while the complement carries the whole
> 1.7395573469680094e-2: the loop runs `g41 → g583 → g42 → g584 → g43` with
> `g583 ≡ g584` and `g41 ≡ g43`, a NESTED DOUBLED POLYLINE — a hairline slit
> two mesh edges deep, out to the tip `g42` and back. There is **one** region,
> so there is no second SHEET and §0b's "one face per sheet" has nothing to
> split. The anchor's "two closed regions meeting at a point" was inference,
> not measurement.
>
> And the pinch is not the solid's own topology: `YANG_NM_EDGE_PROBE` with the
> new four-way bisect of the `after-reloc` → `before-3c-merge` region reads
> **0 over-2 edges at `s4-entry` AND at `after-reloc`** and 2 at
> `before-3c-merge`, so the 4-valent edges are MINTED inside Stage 4 — the
> exact opposite of F0060, whose 14 are in the arrangement at `s4-entry`
> (§0a.1). That is **N78**, and restricting the edge-pinch arm to its spec'd
> Stage-4-ENTRY placement converts P0020 outright
> (`SUPPORTED_CORRECT`), with the first Intersect's own volume unchanged to
> 2e-12 relative. The rest of this entry is the 2026-10-03 night reading and
> is kept verbatim as the record of what was inferred; read the correction
> first.

**State (original entry): OPEN (2026-10-03, P0020; remediation = `specs/yang_tangency_pinch_split.md`
§0b, per-SHEET faces at Stage-6 emission. Netted loud meanwhile by the typed
`YangError::Stage1SelfTouchingLoop` at the consumer.)**

**Paper.** Yang's pipeline reassembles a B-Rep whose faces are trimmed regions
of analytic surfaces, each triangulated through its own parametric domain
(§4.1: the u-v domain is triangulated and the boundary CDT'd into it). A
domain is a region bounded by its loops' images; a loop that returns to one
point bounds two closed regions meeting at a point, which is not one domain.
The paper never addresses a self-touching face because its reassembly (§4.5)
takes the mesh's own per-sheet structure as given — and the method's single
distance tolerance d_p = 1e-7 (§5, `refs/text/yang2025_hybrid_boolean.txt:
745-748`) is what decides whether a contact is a feature at all. Here it
plainly is: the measured contacts are 2.507e-6 and 6.155e-6, 25× and 62× d_p.

**Mechanism.** kernel-v2's Stage-4 `(4a2)` pass `split_pinch_vertices`
(`crates/yang-rs/src/stage4_relocate.rs`; spec `yang_tangency_pinch_split`
§0a, flipped always-on 2026-09-13 for F0060) correctly gives each SHEET of a
self-touching boundary its own mesh vertex at the shared position — the
4-valent edge pinch, certified by the `2 × (A, face) + 2 × (B, face)`
attribution-plus-orientation signature, no tolerance involved. Stage 6 then
emits output vertices 1:1 with `mesh.verts` and walks patch boundaries, so
both sheets land in the SAME output face: its loop visits one position twice,
through two distinct B-Rep vertices. The spec's own §0b already named this as
the next increment ("the split sheets have to become separate FACES with their
own edges and loops"), and §0c recorded the render-side twin as a known
fragility with no corpus case. P0020 is the B-Rep-side corpus case.

**Measured (P0020, 2026-10-03; full anchor in `docs/yang_tail_triage.md`).**
A cylinder boss intersected with a 12-tooth gear prism, then intersected with
a square prism. The first Intersect's cylinder lateral (radius
0.05545100572570601, axis +Y) is pinched at two points; `YANG_COINCIDENT_PROBE`
reads 0 coincident output-vertex groups through `before-validate` and 2
immediately after `(4a2)`, with `YANG_EDGE_PINCH_PROBE` naming
`edge (1012,1015) CERTIFIED (len=2.507e-6)` and
`edge (1033,1036) CERTIFIED (len=6.155e-6)`. The emitted face loop then runs
`g41 → g42 → g43` with `g43` bit-identical to `g41` in world space (|Δ| =
0e0), the two spur edges carrying the SAME `Ellipse` with opposite `normal`
sign. The SECOND Intersect's Stage 1 cannot chart it.

**Why this is not a tolerance.** A sub-resolution refusal in the edge-pinch
arm was written, measured and reverted in the same session: both contacts are
far above d_p, the gate did not fire, and the case was unchanged. The emitted
mesh carries ZERO sub-d_p edges at every checkpoint, and KV15b's shortest §4.3
candidate segment is 2.115e-7, above its own band. There is no collapse to
make and no band to widen: the solid genuinely pinches, and the gap is the
B-Rep's ability to say so.

**Remediation.** Spec `yang_tangency_pinch_split.md` §0b — Stage-6 per-SHEET
face emission, with the point split closing the loops it opens. The cheap
interim alternative, a producer-side Stage-6 refusal of any face loop that
visits one position twice, would move P0020's failure to the op that mints it
(more honest than failing one boolean later) but is a corpus-wide flip: C0058
and F0060 are SUPPORTED_CORRECT *because* the pinch is tolerated downstream.
It therefore needs a full categorized assay in its own cycle, the same
disposition N69 took.

**Netted loud meanwhile.** `tessellate_lateral_holed_cdt` now refuses a
self-touching chart with `YangError::Stage1SelfTouchingLoop { face, vertices,
point }` — raised only on BIT-EXACT world coincidence of two distinct boundary
vertices, so a chart-only collision keeps the pre-existing CDT path. Before,
the same input surfaced `cherchi-rs`'s `duplicate (coincident) loop vertex in
CDT input` inside `MalformedTopology`: equally loud, but naming neither the
pair, nor the pinch, nor the producer — which is why the ledger row had been
read as a ULP-twin family. Pins
`crates/yang-rs/src/tests_unit/s1_self_touching_loop.rs` (mutation-checked
both ways: gate off ⇒ the fixture reproduces the original text verbatim; a
thin notch 5e-4 rad wide still tessellates with every boundary vertex
present).

**Found (2026-12-10, F1's flip, rigid-motion sweep) — a line contact read two ways.** F0060 under motion 2 builds, on the §4.4.2 order, 3 bodies where the unmoved build has 4: the total exact volume agrees to 1e-9 and `geo` is 2.8e-4, inside the band. In the unmoved build the line pinch is split at Stage-4 entry and its copies pair per piece; under motion 2 no line is found at entry and the post-keep split certifies the whole tangent line (length 0.3) by the 2A + 2B certificate, so each copy carries one OPERAND's two sheets and the two pieces touching along it are one body (V 6, E 8, F 4), each operand's surface running across the line. Both are 2-manifold readings of one solid; which copy pairing is THE reading of the owner's "one copy of the line per sheet" (2026-11-26) when the sheets of a piece belong to different operands is unread. Was a loud ERROR on today's order. Not a WRONG; open here.

**Owner ruling (2026-12-10): per piece.** A line where two pieces of the
result touch carries one copy per PIECE (each copy pairs the two sheets that
bound one piece, whichever operands they come from), so F0060 is 4 bodies
under every motion. The post-keep split's per-operand pairing (motion 2) is
the defect; it is open here until the split pairs by piece.

## N75 — the Case-III graze depth is measured at the INFINITE axes' common perpendicular, which may lie off both faces (P0021)

**State: ANCHORED, remediation BUILT and GATED (2026-10-03, P0021).** Spec
`specs/yang_p0021_case_iii_finite_extent_depth.md`. Converts P0021 and its
un-minimized 8-op lineage with `YANG_172_EXTENT=1`; the always-on flip owes
the full release categorized assay (P10), not run in the session that built
it, so the corpus verdict and the pin are unchanged.

**Paper.** §4.2.1 enumerates Fig. 8's five mesh-vs-surface detection cases and
commits to eliminating one of them at discretization time: "Case III the
meshes miss intersections … Here we explain how we eliminate Case III"
(`refs/text/yang2025_hybrid_boolean.txt:436-447`). The object of that sentence
is the **mesh**, and the mesh is of the finite, capped operand — so the
clearance that decides whether a mesh can miss an intersection is the
clearance the two BOUNDED patches realize. §4.5.2 supplies the remedy and its
termination argument: "The algorithm is guaranteed to terminate since the mesh
intersections converge to the spline surface intersections under refinement"
(`:668`).

**Implementation.** `cyl_pair_graze_demand` (`crates/yang-rs/src/boolean/` 
`rim_junction.rs`, spec `yang_172_case_iii_graze_guard.md` §2) computes
`depth = r_a + r_b − d_lines` for non-parallel axes — the penetration of the
two **infinite** cylinders, evaluated at the common perpendicular of their
axis **lines**. Neither face's axial extent enters. The guard already owns the
extent idea (`axial_span`, and the SubSagitta arm's witness check that the
graze "reaches both FACES' axial extents") and §3 deliberately withholds it
from the Boost arm: "the BOOST arm needs no extent check (a finer mesh is
always valid; mirror of Case-IV)".

**Why that withholding is wrong.** It is sound about a *false boost*, which
costs only triangles. It is not sound about the *depth*, because the depth
sizes the boost — and the error runs in the dangerous direction: an
overestimated depth derives too COARSE an N, so the miss survives.

**Measured on P0021.** The two op-2/op-3 boss laterals: the common
perpendicular's foot sits at `s* = −3.302106e-3` on a cylinder whose own span
is `[0, 1.68e-3]` — 1.97 lengths off the far end, on the opposite side. The
depth it reports is `1.480362e-3`; the clearance the finite bands realize is
`2.5197e-5` (**59× smaller**), and the two finite SOLIDS overlap in a lens
only `6.162267e-6` deep, pinched between their nearly coincident base cap
planes. The derived N is therefore **5**, which the self-limiting natural-N
gate (naturals 10 / 12) absorbs, while the realized clearance demands 33. The
guard's own phase filter prints the proof it then discards:
`[graze-guard] pair=(6,2) n=5 meshes_touch=false` — `meshes_touch=false` is an
exact (Cherchi tri-tri) statement that the natural meshes miss an
intersection the surfaces have, i.e. Case III by definition.

**Consequence.** Stage 2 derives no cylinder×cylinder curve at all (output
half-edge kinds `{Arc, EllipseArc, Line}`, **zero `SurfacePair`**; `KV2_OUT_` 
`CURVE_CENSUS` reads `plane×curved chords: 0` on every op, so this is NOT
P0007's carried-chord family). Both laterals survive un-trimmed against each
other and genuinely interpenetrate — face 28 sits `6.08e-6` inside face 32's
cylinder — caught only one crate later by kernel-v2's render-resolution
`validate::selfx` gate, the C0116 class.

**Mutation-certified.** Ignoring A's own axial span in the finite-band witness
makes it return `1.4803612303380738e-3` — bit-for-bit the number the existing
guard uses. The deviation is that single substitution. Ignoring B's span gives
`6.758677e-4`; both mutations turn the new pins RED.

**Remediation.** `cyl_band_overlap_clearance` witnesses the overlap on the two
faces' OWN axial spans (closed form in `s`, deterministic circumferential
walk; a reported value is a real overlap point, hence a sound LOWER bound —
the safe direction, A14.3), and recovers the closed-form depth exactly when
the common perpendicular is in-extent (so the existing population is
byte-identical). A flagged pair whose demand the natural gate would absorb,
whose meshes are proven disjoint, and which has an on-face witness then walks
rungs `base·2^k` re-asking the exact tri-tri predicate, demanding the first
rung at which the meshes meet. No sagitta margin is interposed and none is
needed: swept over 16 Stage-1 density floors, `meshes_touch == true` ⟺
`SUPPORTED_CORRECT` at all 12 floors measured both ways.

**Second observation (its own follow-up, not this deviation's remedy).**
Nothing downstream could have rescued it: the §4.5.4 rim-graze retry fires
only on `natural_broken`, measured by `output_improper_count` on the
boolean-resolution mesh — the very mesh whose coarseness is the defect. It
reads 0 improper contacts, so the retry never runs, and the defect only
becomes observable where no refinement path remains. The two-layer
disjointness `validate/selfx.rs`'s header documents; the trigger reads the
layer that cannot see the class.

## N76 — a boolean OUTPUT loop could traverse one intersection curve TWICE (P0017)

**State: RESOLVED (2026-10-03 night, P0017).** Ledger
`docs/yang_tail_triage.md` 2026-10-03 (night). Pins
`crates/yang-rs/src/brep.rs` `n76_curve_backtrack_tests` and
`crates/test-harness/tests/n76_output_curve_backtrack.rs`.

**Paper:** §4.1 — a trimmed surface's tessellation is the CDT of its
parametric DOMAIN, bounded by the images of its boundary curves
(`refs/text/yang2025_hybrid_boolean.txt:340-380`, Fig. 6: "A trimmed surface
(a) is triangulated using CDT (b) … and remove the trimmed area as in [Diazzi
et al. 2023], if it's a trimmed surface, generating a watertight mesh"). A
boundary that covers one curve twice does not bound a domain, and nothing in
the paper's pipeline emits one.

**Divergence.** `boolean_once` emitted a face loop in which two consecutive
half-edges carried the SAME `Curve::SurfacePair` and left their shared vertex
in the SAME tangent direction — one covering the other, with a zero-width
spur between them pointing OUT of the material. No postcondition saw it. The
only consequence surfaced one crate later, in kernel-v2's render tessellator,
and blamed the wrong component: `TessellationFailed { reason: "ring rejected
by CDT (degenerate/self-intersecting)" }`.

**Measured (P0017, `FaceId(28)`).** A cone sliver — apex
`[-2.4969834927697054e-4, 5.17e-4, -2.7e-5]`, axis `+x̂`,
`half_angle = 0.8757228702119423` — whose loop is `Arc(136) +
SurfacePair(137) + SurfacePair(138)`. The arc is the constant-`h` rim circle
at `h_arc = 3.606374095271683e-4`, exactly straight in the `(θ·r_unroll, h)`
chart. Half-edges 137 and 138 carry one and the same pair:

```
Cylinder { axis_point: [-4.709225775969472e-4, -4.215112535003616e-4,
                         1.366432516812921e-4], axis_dir: +ŷ,
           radius: 8.322345964738464e-4 }
Cone     { apex: [-2.4969834927697054e-4, 5.17e-4, -2.7e-5],
           axis_dir: +x̂, half_angle: 0.8757228702119423 }
```

Substituting the cone's own `(θ, h)` parametrization into the cylinder gives
`(A + h)² + (B + h·tanα·cos(θ − φ))² = R²` with `A = 2.2122422831997665e-4`,
`B = −1.6364325168129212e-4`, `φ = −3.0705437195527816` — a quadratic in `h`
whose far root sits at `h₋ ≈ −7.03e-4` (the opposite nappe, 1.06e-3 away), so
on the face's own nappe the pair curve is the single-valued graph `h₊(θ)`.
Evaluated at each ring node's own θ, `h₊` reproduces nodes 0, 3, 4, 5, 6, 7
and 8 to `0`, `−6e-19`, `6e-15`, `2.7e-17`, `3.3e-19` (nodes 1 and 2 are the
arc's own samples and miss it by 4.53e-7 and 6.39e-8, as they must). Hence

```
θ:      0            0.1420979      0.2999498
        node 0       node 3         node 5
he 137  spans   [0.1420979, 0.2999498]
he 138  spans   [0,         0.2999498]   ⊃ 137
```

`h₊(θ) − h_arc` has EXACT zeros at both of the arc's endpoints
(`h₊(θ₃) = 3.606374095272e-4 = h_arc` to the bit), dips to **−5.0010e-7** at
θ ≈ 0.0712 and is positive beyond, so the material region is the LENS between
rim and curve over `θ ∈ [0, 0.1420979]`, chart area ≈ 7.3e-8 — an independent
integral confirming N71's canonical `+7.175427296555491e-8`. Beyond
θ = 0.1420979 the lens is empty and the curve bounds the NEXT band up.

**Not a sampling artifact.** Every one of the nine rejected ring points lies
on the cone to machine precision (`r − h·tanα` = 0, −1.08e-19, worst
6.93e-16 = rel 1.6e-12), so its chart image is exact; the ring's four proper
self-crossings (`1–2 × 7–8`, `3–4 × 6–7`, `3–4 × 7–8`, `4–5 × 6–7`) are in the
geometry the loop declares. Density cannot be the remedy and must not be
reached for: forced rim N = 35 passes, N = 50 fails DIFFERENTLY
(`reassembled output would be non-2-manifold`), N = 66/71/100/200 pass. A
lottery, not a convergence.

**Both uses, one locus.** `he 136`'s twin lives in `FaceId(29)` (a Cone, the
band above, sharing the rim); `he 137`'s twin `he 181` and `he 138`'s twin
`he 180` are **both in `LoopId(30)` of `FaceId(30)`, a Cylinder** — the cut
face, carrying the mirror spur. Exactly two loops double-cover the curve and
both exhibit the backtrack at node 5.

**The fix — the curved twin of a normalization the crate already performs.**
`BRep::normalized_without_backtrack_spikes` (task #146, F0064) already merges
a consecutive straight pair `(a→v, v→b)` that is collinear AND reverses, on
the INPUT operands. Its collinearity has to be MEASURED
(`|d1×d2| ≤ 1e-9·|d1||d2|`) because `Curve::LineSegment`'s `PartialEq` is
kind-only. A curved pair needs neither test: `Curve::SurfacePair`'s
`PartialEq` compares both defining surfaces, so `e1.curve == e2.curve`
already means ONE curve, and the tangent at the shared vertex is exact,

```
T = n̂_a × n̂_b          (surface_distance_and_normal — the same unit normals
                          relocate_onto_implicit_pair Newtons on)
|n̂_a × n̂_b|² = sin²θ    (that operator's own `det`, reused with its
                          MIN_FEATURE_SIZE² rank floor — no new constant)
```

Two arcs of one smooth curve leaving `v` take either OPPOSITE tangent
directions — a plain split of one boundary, kept untouched — or the SAME one,
in which case one covers the other. The discriminant is the sign of
`((v−a)·T) · ((b−v)·T)`. Measured at P0017's node 5:
`T = [-0.10359312964056333, -0.9892792304044337, -0.10293234565327337]`,
chord cosines **0.998741** and **0.995439**, same side, product negative.

`BRep::normalize_output_curve_backtracks` applies it at the end of
`boolean_once`, on every path (pass 1 and every §4.5.2 / §4.5.4 rung),
rewriting LOOPS and the EDGE table only — the mesh, the tessellation map and
both attribution maps are the boolean's own result, not a tessellation of this
topology. Merged-away edge indices are left unreferenced; every consumer
enumerates edges through the faces' loops. The fire count is 0 for any valid
loop, so the output is byte-identical everywhere else (P0017 reports
`[n76] op=Subtract merged 2 curved backtrack spike(s)` — the two loops above,
exactly).

`FaceId(28)` becomes the exactly-correct two-edge LENS `Arc(node0→node3) +
SurfacePair(node3→node0)`, and `FaceId(30)` merges the mirror pair to the same
undirected edge, so the twin pairing closes — `from_yang_brep` keys it on
`(vertex pair, CurveKey)`, never on edge index. That loop was already in its
vocabulary: the `lens_bigon` arm admits two non-`Seg` edges on DISTINCT
curves, and still refuses a SAME-curve bigon (the zero-area form). The three
mirrored developable `loop with fewer than 3 edges` walls —
`tessellate/developable.rs`, `validate/faces.rs` and `validate/faces/cone.rs`,
moved TOGETHER so no twin is silenced — go to `< 2`. N71 is what made a bigon
measurable there: its vertices-only shoelace is identically 0, its canonical
chart polygon is not.

**Fails closed** (derives nothing, the loud wall stands) at a tangency of the
two surfaces, at a point on a defining surface's axis, on a chord whose
tangential component does not dominate (`CURVE_BACKTRACK_MIN_COS = 0.5`, a
decisiveness floor and never an acceptance band — an arc may sweep far enough
for its chord to turn away from the shared vertex's tangent), and when the
pair IS the whole loop (`e1.start == e2.end`): a loop that is nothing but a
spur encloses no area and there is no merged edge to make.

**Residue.** The rule is scoped to `Curve::SurfacePair`. `LineSegment` is out
by construction — its `PartialEq` cannot establish that two edges share one
curve, which is exactly what the straight rule measures for itself. The conic
variants (`Circle`, `Ellipse`, `Parabola`, `Hyperbola`) WOULD be established
by `PartialEq` and have closed-form tangents, but no corpus case shows a
doubled conic edge in one loop; that extension is open. And the question of
why Stage 5/6 emitted the spur at all — the arrangement at natural rim N = 25
cannot resolve a 5.0010e-7 lens whose own rim chord sagitta is 3.41e-6, Yang
§4.5's Case V — is recorded, not fixed: the normalization makes the OUTPUT
correct, and the N-lottery above says the resolution half has no monotone
remedy to reach for.

## N77 — seam feet were anchored greedily PER FACE, so an interleaved run of rim-sharing bands keeps the annular form (P0019)

**State: RESOLVED (2026-10-03 night, P0019) but GATED on
`YANG_SEAM_COMPONENT=1|on` — the full-corpus proof is OWED (it moves minted
seam feet, hence render phase, for every canonical band with a rim-sharing
neighbour).** Ledger `docs/yang_tail_triage.md` (P0019 row). Pin
`crates/kernel-v2/tests/n77_component_seam_anchoring.rs`.

**Paper.** §4.4.2 "B-Rep Booleans"
(`refs/text/yang2025_hybrid_boolean.txt:574-605`) restores an output face from
"the corresponding parametric surfaces and boundary curves" it bounds. A
closed boundary curve's start/end vertex is not one of those: it is a cut
point the representation needs and the geometry does not — Stroud's fake edge
— so where it sits is free, and the paper's restoration says nothing about it.
That freedom is exactly what the fix spends.

**What was wrong.** `crates/kernel-v2/src/recover.rs` turns a cylinder/cone
face whose two loops are both closed circle rims into the canonical 4-edge
`[rim, seam, rim, seam]` lateral — the only two-rim form
`validate_cone_face` / `validate_cylinder_face` accept. It did so in two
greedy per-face passes over the output's faces in index order: PASS 1 pairs a
rim pair that already shares an azimuth (and PINS both rims' anchors, because
a rim shared by two laterals must emit ONE closed edge), PASS 2 mints the
exact on-circle foot for a rim that has none. PASS 2 deliberately never moves
an anchor a previous face fixed, so a band that reaches it with BOTH rims
already pinned at different azimuths has nowhere to go: it takes the arc
fallback and the face stays ANNULAR (outer loop = one rim, inner loop = the
other), and the assembler then refuses its own output.

Nothing in the greedy order prevents that. It happens whenever the faces that
DO pair interleave with the ones that do not along a run of rim-sharing bands
— a closed lathe profile revolved about an external axis (P0019's rim CYCLE)
being the extreme case, but a 4-band CHAIN reproduces it too (the pin's `ring`
fixture: PASS 1 pairs faces 0 and 2, pins four rims, and face 1 then sees
|Δaz| = 2.51327412287182916e-1 rad between two pinned anchors).

**Measured on P0019** (`KV2_RECOVER_PROBE=1`, release) — a genus-1 ring of
five cone bands, no planar cap anywhere, all five faces valid two-closed-chain
candidates with 4 retained vertices per rim:

```
pass1 face 0: daz=2.61799387799148686e-1 daz*r=1.63830377525321175e-1 band=2.57608556135408847e-9 -> UNPAIRED
pass1 face 1: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
pass1 face 2: daz=2.61799387799149130e-1 daz*r=1.71762798306361403e-1 band=2.57608556135408847e-9 -> UNPAIRED
pass1 face 3: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
pass1 face 4: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
```

2.618e-1 rad is **π/12 exactly** — a whole Stage-1 lattice step, not noise, so
this is not a tolerance question. Faces 1/3/4 pin all five rim anchors; faces
0 and 2 keep the annular form and the subtract STOPs with
`CurvedGeometryMismatch { face: FaceId(17), reason: "cone face with inner
loops is outside the KV6c vocabulary" }` — the latent N73's cone-rim sense
derivation unmasked.

**The rule, already written down for the other copy of it.** SI5's STEP ingest
states it in `specs/step_import_si5_exact_analytic_ingestion.md` ("Alignment
is not pairwise"): two bands sharing a full-circle rim are *necessarily*
coaxial, because a shared full circle is each surface's own rim, so the
constraint is **per connected component of rims-joined-by-bands** — "pick one
anchor direction per component and re-anchor the rest to it. A component
containing two *pinned* rims … whose directions disagree is a refusal."
Admissible for the reason above: sliding a closed edge's anchor along its own
circle changes no boundary point.

**As implemented** (`recover.rs`, PASS 1C, after PASS 2 so the increment is a
single gated block):

1. **Union** the two rim chains of every lateral candidate whose rims are
   verifiably coaxial with its own axis — both rim normals ∥ the axis and both
   rim centres on one axis-parallel line. A band that fails the check joins
   nothing and keeps the ordinary greedy path, so the component rule never
   anchors against a line that is not the rims' own.
2. **One seam DIRECTION per component**, as a frame-free unit radial vector ⊥
   the component axis — not an azimuth, because the bands of one component may
   report their axis with EITHER sign (P0019's five cones alternate ±ẑ) and
   `ortho_basis(+ẑ)` / `ortho_basis(−ẑ)` are different frames. Chosen, in
   order: (1) a PINNED rim's anchor (PASS 0's torus bands), two pinned rims
   disagreeing being a component refusal, verbatim per the SI5 rule;
   (2) an already-anchored COAXIAL lateral of the same output, keeping the
   C0117 cross-component phase coherence PASS 2 established; (3) the
   component's FIRST NATURAL SEAM — the lowest-face-index band whose rims
   already retain an azimuth-aligned vertex pair (PASS 1's own predicate), at
   that pair's rim-a vertex, so a band PASS 1 would have paired keeps its own
   existing feet exactly; (4) else that scan's smallest-|Δaz| rim-a vertex.
3. **Anchor every rim of the component at that direction**: an existing vertex
   within the band (`existing_foot`'s own predicate) or the exact minted foot
   `c + r·dir`, on the circle both adjacent surfaces declare.
4. **Per band, verify the ruling** — the two feet must share an azimuth to the
   validator's own `cyl-seam-not-ruling` bound (`SEAM_RULING_TOLERANCE` =
   1e-12, the F11 lesson). A band whose two rims still disagree is REFUSED and
   keeps the arc fallback. Recovery is a pure rewrite with no error channel by
   design (P9: `from_yang_brep` is the single authority on a malformed
   output), so the refusal is conservative here and loud one layer down, where
   `validate_*_face` names the face; `KV2_RECOVER_PROBE` prints the measured
   offset and the component for every band either way.

On P0019 all five bands seam, with measured ruling offsets `0`,
`3.64200648169714843e-17`, `3.64200648169714843e-17`,
`2.88796976369154685e-17`, `1.27195530643449169e-17` against the 1e-12 bound,
and the case lands SUPPORTED_CORRECT in 0.3 s. Oracles adjudicated at the
conversion by the exact-membership lattice (stable at every rung and both
phases: components 2, boundary_chi 2 = the genus-1 ring's 0 plus a χ-2 body,
two bodies; 1024-cell phase-0.5/0.25 totals 1.216869e0 / 1.216863e0, mean
1.2168660e0, against the kernel's tessellated 1.214852e0 = rel −1.66e-3, the
inscribed-lathe chord deficit). `euler_target` is hand-adjudicated to **0**,
not the generator's 2: the χ oracle reads the MAIN body's mesh only and Main
IS the ring (one shell, V 355 − E 1065 + F 710 = 0); the lattice's 2 is the
SUM over both components, which is what `expected_volume` compares against.
`derived_meta` cleared.

**Pins.** `crates/kernel-v2/tests/n77_component_seam_anchoring.rs`, both
fixtures a lathe through a REAL boolean (an end-shave subtract of the
`axial < 0.1` slab — a strictly AABB-disjoint union will not do, task #134's
passthrough skips yang entirely so recover is never called):

* `a_rim_run_that_defeats_the_greedy_order_converts_under_component_anchoring`
  — a 4-edge all-oblique closed profile revolved a full turn about an external
  axis. RED→GREEN: with the gate off it raises P0019's wall VERBATIM
  (`CurvedGeometryMismatch { face: FaceId(11), reason: "cone face with inner
  loops is outside the KV6c vocabulary" }`); with it on the solid assembles,
  validates, carries exactly ONE ring (the shaved cap's inner rim — a band
  still annular would add one), and its faceted volume sits just below the
  closed-form Pappus `21.5π − π·4.796296296296296e-2`.
* `a_rim_chain_the_greedy_order_already_handles_keeps_its_solid` — the barrel
  washer (two cone bands at a shared rim, inner cylinder, two annular caps).
  Deliberately NOT a bitwise pin: the component rule chooses a different
  representational azimuth, so minted feet DO move. What may not move is the
  SOLID — identical V/E/F/R census and volume within 1e-9 relative, both just
  below the closed form `(8/3)π − π·8.008333333333333e-2`.

Mutation-checked both ways: neutering `seam_component_mode()` to `false` fails
the GREEN half with the verbatim KV6c wall; widening the per-rim reuse band
from `band` to `1e9·band` (so a rim reuses a far-off vertex instead of minting
the exact foot) makes the step-4 ruling check refuse and BOTH fixtures fail
with the same wall — the designed refusal firing, not a silent pass.

**Recorded on the way (no customer left).** `yang_rs::BRep::new` REFUSES the
annular cone band as INPUT — `MalformedTopology("… cone periodic strip (2
encircling rims) not yet supported (KV14 Slice E holed frustum band — later
sub-slice)")` — while yang's own Stage 5 EMITS exactly that form, and `BRep`'s
fields are `pub(crate)`, so only a real boolean can produce one (which is why
the N73 pin could not carry P0019's shape and why these fixtures go through
`boolean_op`). With component anchoring on, every band reaching kernel-v2 is
seamed, so that asymmetry has no customer; it stays a latent of the gate-off
path and of any future producer of a 2-encircling-rim input.

**Owed.** The `full_corpus_categorized` proof, and the flip from opt-in gate to
always-on with a kill switch (the N75 shape). Until then the P0019 category pin
in `assay_kv2.rs` stays `Error`, which is what the default build measures.

**Amendment 2026-10-05 — PASS 1C had dropped the F11 rule.** The flip to
always-on (2026-10-03 night) made two test-harness pins red that the corpus
does not carry: `f11_disjoint_cut_on_r14_bore_succeeds` (a box Cut that misses
a thin-wall tube, bore r = 0.014) and `gear_flange_union_builds_full_height`
(the user's spur gear ∪ coaxial flange), both
`CurvedGeometryMismatch { reason: "cylinder face with inner loops is outside
the KV5a vocabulary" }`. `KV2_RECOVER_PROBE=1` localizes both to PASS 1C's own
ruling check: `pass1c component 3 face 3: off=3.66374047766626663e-12
tol=9.99999999999999980e-13 -> REFUSED` (the tube; the gear's bore band
8.47258527511829778e-12). The cause is the step-4 anchoring rule as written
above — "an existing vertex within `band`, else the exact minted foot
`c + r·dir`" — applied per RIM: the tube's bore component took `dir` from the
already-anchored coaxial outer wall (rule 2, the C0117 phase coherence), one
bore rim then REUSED a retained vertex 2.6e-10 rad off `dir` (inside `band`,
≈1e-9 relative) while the other rim MINTED its foot AT `dir`, and the two feet
of that one band were no longer a ruling to the validator's 1e-12. That is
F11 verbatim (commit 0c1cb420, 2026-09-15): PASS 2 states "a reused foot fixes
its minted twin's azimuth; two reused feet that are not a ruling take the arc
fallback", and PASS 1C, written three weeks later, mints against `dir` instead
of against the reused neighbour. The r = 0.015 twin of the tube passes only
because both bore rims happen to retain a vertex at the outer wall's azimuth
(`off = 0`).

Remedy (same commit as this amendment): step 4 is now two steps. (a) REUSE
anchors every rim that retains a vertex within `band` of `dir`. (b) MINT gives
each remaining rim the EXACT radial direction of an anchored rim it shares a
band with — breadth-first across runs of minted-only rims, so a whole run
hangs from one reused foot on one ruling — and only a component with NO
anchored rim mints at `dir` itself. The per-band ruling check is unchanged and
still refuses two reused feet that are not a ruling (PASS 2's own fallback).
Phase coherence is untouched: every foot stays within `band` of `dir`, far
below the sagitta C0117 cares about. Both pins are green; the
`n77_component_seam_anchoring` ring and barrel pins are unchanged.

Pin: `crates/kernel-v2/tests/n77_minted_foot_follows_its_reused_twin.rs` —
F11's tube through the adapter's REGION path (`compute_regions` annulus →
`make_face_from_region` → extrude → the disjoint box Cut). Which bore radius
trips the rule depends on which lattice vertices the yang rims retain, and
that differs between the adapter-level entry and the engine's: measured on the
pre-amendment code, the kernel pin's r = 0.015 bore reads
`off=1.26699317704037630e-11 -> REFUSED` and its r = 0.014 bore `off = 0`,
the mirror of the harness test. Both radii are pinned (RED→GREEN at r = 0.015;
the always-green twin at r = 0.014), plus the coaxial disc-minus-disc tube
(coplanar caps, nothing minted) as the shape's canonical-form pin. A hand-built
quarter-arc annulus profile does NOT reach the rule (its rims retain the same
four azimuths top and bottom; seams either way) — the pin has to enter where
F11 does.

Corpus proof (2026-10-05, release, 8 jobs, 900 s budget, wall 1120 s):
**324C / 0W / 22E / 5EE / 0T over 351**, `results.json` byte-identical to the
canonical snapshot — zero moves either way; the rewrite tier green.
## N78 — the EDGE-pinch split runs at a SECOND site, where the pinch is Stage 4's own, not the arrangement's (P0020)

**State: OPEN (2026-10-03 night-later, P0020). Remediation BUILT and GATED
OFF — `YANG_EDGE_PINCH_ENTRY_ONLY=1` restricts the edge-pinch arm to the
Stage-4-ENTRY placement its own spec fixes twice. P0020 and its un-minimized
lineage both convert ERROR → SUPPORTED_CORRECT under the gate. The flip needs
a `full_corpus_categorized` run (not run here).**

**Paper.** Yang §4.5's reassembly consumes the EXACT mesh boolean's topology:
the arrangement is the authority on what the output's point set does, and the
pipeline's later stages refine geometry onto analytic surfaces without
inventing topology. A non-manifold edge in the output is therefore a statement
about the solid — Yang's own Case V (`refs/text/yang2025_hybrid_boolean.txt:
440-445`: "both the meshes and surfaces intersect") is resolved from the
arrangement, and §4.5.3's reversed-point correction (the pass measured below)
is a *geometry* repair, expressly not a licence to change what touches what.
A 4-valent edge that exists only after Stage 4 has collapsed vertices is thus
not evidence of a pinched solid at all.

**Mechanism.** `specs/yang_tangency_pinch_split.md` fixes the edge-pinch
split's placement twice, by measurement — §0a.3 ("**Therefore the split must
run at Stage-4 ENTRY, before the §4.4.1(b) merge**", because the merge
destroys the `2 × A + 2 × B` evidence the certificate needs) and §0b ("**The
placement.** It must run at Stage-4 ENTRY. Run at the existing (4a2) site it
is inert on F0060"). The code arms it at BOTH sites:
`crates/yang-rs/src/stage4_correct.rs` calls `split_pinch_vertices(…, true)`
at Stage-4 entry AND passes `edge_pinch_split_enabled()` again at `(4a2)`.
The late site reads the §0a certificate on a mesh Stage 4 has already
collapsed, where the certificate's stated premise — §0a.1, "the exact mesh
boolean hands it over, which is the honest output for a line-pinched solid" —
no longer holds. Splitting there cuts a zero-width SLIT into an output face
(the formerly-interior 4-valent edge becomes two boundary edges of the same
patch, which stays connected around it), Stage 6 emits the slit, and the next
boolean's Stage-1 chart has no representation for a doubled boundary polyline.

**Measured (P0020, 2026-10-03 night-later; full anchor in
`docs/yang_tail_triage.md`).** `YANG_NM_EDGE_PROBE`, with three new
checkpoints bisecting the `after-reloc` → `before-3c-merge` region, verbatim
on the pass that emits:

```
[nm-edge s4-entry] 3022 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge after-reloc] 3022 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge after-moved-mint-weld] 3020 tris, 0 open edge(s), 2 over-2 edge(s)
[nm-edge after-beyond-corner-trim] 2508 tris, 0 open edge(s), 4 over-2 edge(s)
[nm-edge after-fan-retriangulation] 2498 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge before-3c-merge] 2488 tris, 0 open edge(s), 2 over-2 edge(s)
[nm-edge before-3c-merge]   (1012,1015) n=4 … attrs=[Some((A, 2)), Some((A, 2)), Some((B, 229)), Some((B, 229))]
[nm-edge before-3c-merge]   (1033,1036) n=4 … attrs=[Some((A, 2)), Some((A, 2)), Some((B, 228)), Some((B, 228))]
```

The arrangement hands over a MANIFOLD mesh (0 over-2 at `s4-entry` and at
`after-reloc`). The moved×minted weld mints 2 non-manifold edges elsewhere;
the beyond-corner trim leaves 4; the §4.4.1 fan re-triangulation clears every
one of them (0); and `sweep_reversed_intersections` (§4.5.3, which "corrects
reversed points by edge-collapsing the offending next-point") mints the TWO
that reach `(4a2)` — `(1012,1015)` len 2.507e-6 and `(1033,1036)` len
6.155e-6, each a legitimate-looking `2 × (A, 2) + 2 × (B, 22x)` certificate.
Contrast F0060 (§0a.1): **14 over-2 edges already at `s4-entry`**, from the
arrangement, which is why ITS split is honest.

**Effect, and why it is capability and not tolerance.** Both minted contacts
are 25× and 62× the paper's single distance tolerance d_p = 1e-7
(`refs/text/yang2025_hybrid_boolean.txt:745-748`), so no band can tell them
from F0060's: the discriminator is PROVENANCE, which the placement encodes
and the certificate cannot see. A sub-resolution refusal in the arm was
written, measured and reverted on 2026-10-03 night (it does not fire). With
the arm restricted to entry, `(4a2)` reads
`v1012 edge (1012,1015) star-valence 4 — bail` and splits 0 copies, the
minted edges stay in the mesh (tolerated by the fwd=rev pairing rule, §0's
documented behaviour), no slit is emitted, and the chain completes.

**Adjudication of the conversion.** The exact-membership and sidecar
topology oracles do not cover explicit Intersect combines
(`[exact] P0020: NOT COVERED — feature 4 (Boolean Combine): operation
BooleanCombine ("Intersect" — only Union composes)`), so the adjudication is
a DIFFERENTIAL on the first Intersect's own output, dumped to OBJ at
`S453_KEEP_OPS=3` and integrated independently:

| gate | render topology | divergence-theorem volume |
|---|---|---|
| OFF (today) | `vertices: 1573, edges: 4713, faces: 3134, chi: -6, shells: 1, boundary_edges: 24, nonmanifold_edges: 0` | 2.967214873285e-04 |
| ON | `vertices: 1569, edges: 4701, faces: 3126, chi: -6, shells: 1, boundary_edges: 24, nonmanifold_edges: 0` | 2.967214873279e-04 |

The two solids agree to **2.0e-12 relative** — summation-order noise. The
gate removes the slit's 16 render vertices and 8 triangles and changes no
geometry, so the downstream `SUPPORTED_CORRECT` (χ 2, 1 body, watertight,
positive volume) rests on the same solid the ERROR path was already building.
P0020's meta keeps `derived_meta: true`: its χ/volume cannot be adjudicated
independently until the exact-membership reader covers Intersect.

**Remediation.** Restrict the edge-pinch arm to the Stage-4-ENTRY placement
(`YANG_EDGE_PINCH_ENTRY_ONLY=1`, built, gated off) — the spec's own measured
conclusion, applied. The SECOND half, not done here and not P0020's wall: the
§4.5.3 edge collapse should not mint a non-manifold edge on a manifold mesh at
all. That is a mesh-updating capability gap (§4.4.1), it still leaves two
tolerated non-manifold edges in P0020's first Intersect, and it is the next
session's work.

**Pins.** `crates/yang-rs/src/tests_unit/s1_self_touching_loop.rs` — the
production SLIT/two-region classifier (`loop_self_contact`) on both shapes: a
doubled excursion reads `(2 edges, area2 = 0.0)` with the complement carrying
the whole square, a figure-eight reads `(4 edges, |area2| = 2.0)`, and the
end-to-end spur fixture requires the wall's text to name the SLIT. Mutation-
checked: a classifier that returns a constant area fails three of the five.

## N79 — Stage 0 welded a near-coplanar pair's VERTICES onto the shared plane but left face B's stored plane and rim circle on its own (`error_oct4.waffle`)

**State: RESOLVED (2026-10-04). `stage0::plane_weld` — always-on (its kill
switch `YANG_PLANE_WELD` was deleted 2026-10-16, cleanup Phase 0's knob
item), spec `specs/yang_455_coplanar_plane_weld.md`. Corpus
run recorded in the roadmap status header.**

**Paper.** Yang §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:717-731`)
replaces the overlap of two coplanar faces by ONE shared trimmed surface with
identical meshes on both models, whose boundaries "share identical sampling
points". The paper assumes the faces are coplanar. The implementation's
near-band (N-#178, `specs/yang_178_subres_coplanar_gap_stop.md`) admits a
sub-resolution gap (`≤ band/100`) as coincidence-authoring noise and dissolves
it — an EXTENSION already recorded at the #178 entry above. This entry is the
consequence that entry did not reach: a dissolved gap must be dissolved
EVERYWHERE the pair's geometry is read, not only in the mesh vertices.

**Mechanism.** `stage0_preprocess` snaps every loop vertex of a cross pair
onto the group's canonical plane (face A's; `stage0/mod.rs` snap phase) and
lifts every overlay vertex onto it (`Frame::lift`). Face B's
`Surface::Plane` and the `Curve::Circle` centre of a rim on it were never
rewritten (`PairPlane::face_a`'s doc records the stored plane "up to `band`
away" as accepted). Two Stage-1 consumers read the stored circle and so place
their points on B's plane: the uniform rim samples
(`stage1_tessellate.rs`, `c + r(cosθ·e1 + sinθ·e2)`) and the opposite-rim
image of a rim crossing (`stage0/rim_chords.rs::opposite_rim_image`, which
strips the axial component and re-attaches it at the opposite circle's stored
centre). The seam vertex, the corners and every overlay mint sit on A's. On a
welded pair each rim ring therefore carried every crossing twice, `gap` apart
along the normal.

**Measured (2026-10-04, a user document).** A 100 × 85 × 10 mm frame with an
80 × 75 mm hole; a sketch on its top face; a Ø22.36 mm circle centred on the
hole's corner vertex (its rim through the frame's outer corner); a 10 mm
through-cut. The app's `computeFacePlane` reads the sketch origin from the
render mesh's `Float32Array`, so the cut's caps sit at `f32(0.01)` and
`f32(0.01) − 0.01`: 2.235e-10 below `y = 0.01` and below `y = 0`. Both pairs
weld. With the circle centred on the hole corner the top and bottom caps'
crossings of the hole edges share exact azimuths, one of them exactly 90°
from the seam; the Stage-1 self-contact refinement reached N = 56, which
samples 90°:

- `circle edge 0: two distinct rim-crossing overrides claim uniform sample
  k=14 (n_seg=56): first (−0.04000000003725291, 0.009999999776482582,
  −0.02631966009687242) then (−0.04000000003725291, 0.01,
  −0.02631966009687242), 2.235e-10 apart` — the mirrored image on B's plane,
  the own crossing on A's;
- with that row (row 5 of `specs/m8_rim_override_uniform_merge.md`) made
  distance-based instead of bit-based: `Stage-1 mesh of one operand
  self-intersects: 12 improper triangle contact(s) … between faces 0 and 2`
  — operand B's cap and lateral meeting in T-junctions between the twins.

**Fix.** `stage0::plane_weld::weld_coplanar_planes` runs in `boolean()`
after the §4.5.5 edge-in-plane identification and before
`stage0_preprocess`, on the same scan and plane groups: every participating
face whose UNIT plane is not the canonical plane bit for bit is rewritten
onto it (orientation kept), with the in-plane anchor of every curved edge on
it and its loop vertices `Frame::snap`ped, through
`BRep::rebuilt_with_geometry`. A group already on its canonical plane is
skipped, so bit-exact coplanar input is byte-identical (no rebuild). Row 5 of
the uniform-merge rule now inserts a second sub-TAU twin at its own angle
(the generic band-close-twin behaviour) after the row-3 real-scale wall.

**Pins.** `tests_unit/plane_weld.rs` (identity on bit-exact and pair-less
input; the residual cap's plane, rim centre and seam vertex at the canonical
plane bit for bit with A untouched; the residual through-cut equal to the
exact cut in face count with every top vertex exactly on the plane);
`rim_override_same_slot_repeat_dedups_conflict_is_loud` (row 5 both rims).
The document replays with no engine error, all mesh oracles PASS, volume
2.301939e-5 m³ against the analytic 2.301865e-5 m³ (render chord deficit).

**Upstream producer — fixed the same day.** The app derived face sketch
planes from f32 render geometry (`store.svelte.js::computeFacePlane`; only
ghost face ranges carried the engine's exact plane). `render_view.rs` now
emits the engine's f64 plane for every planar face range and the UI takes
it; pinned by `app/tests/gui/face-sketch-exact-plane.spec.js` (spec §7). The
kernel weld stays — imported STEP carries the same class.

## Compliance-matrix catch-up (2026-10-16/17) — N80–N94

The paper-ordered compliance matrix (`docs/audits/yang_2025_audit.md`,
2026-10-16) walked §3–§4 one procedural statement at a time and found
deviations no entry recorded. They are entered here under the P2 rule, one
entry per matrix finding (O = order, U = unledgered substitute, M = missing
mechanism). Each is **OPEN** unless it says otherwise: none was signed, and
none is fixed by being written down. Paper cites are lines of
`refs/text/yang2025_hybrid_boolean.txt`; code cites are at `633cd879`
(function names are the stable part). Matrix rows are named in each entry;
the rows' ledger column now carries the id.

### N80 — Inside/outside classification runs BEFORE §4.3 optimization and §4.4.1 updating, on the raw arrangement (matrix O-1)

**Paper.** §4.4.2 (`:574-578`, right column): "After trimming the meshes
using the intersection curves, we directly apply a standard inside/outside
classification step [Cherchi et al. 2022] to identify the triangles that
need to be retained." The order is §4.3 optimize the intersection points →
§4.4.1 trim and update BOTH meshes (r_A = r_B = r) → classify. §3 / Fig. 2e
(`:318-321`) classifies per mesh PATCH.

**Implementation.** Stage 2 (`cherchi_rs`, the exact labeled arrangement)
computes Cherchi 2022's labels with the arrangement; `boolean_once` keeps
the op's triangles at step (3) (`boolean.rs:2135` `la.keep_set(op)`),
compacts the kept submesh, and only then runs §4.3 relocation and the
§4.4.1 update (`stage4_construct::update_patches`) on that ONE submesh.
Classification is per Cherchi PATCH — cut by the RAW mesh-intersection
curves before any optimization, one exact ray per patch, on a soup dropped
once the arrangement is built — not per patch of the optimized curves
(corrected 2026-10-17 by the design survey; first written "per arrangement
CELL").

**Consequences.** (1) "r_A = r_B = r" cannot be two meshes sharing one
point: after the keep the two operands' triangles along a curve are one
mesh's two sides of a seam, and the rule becomes "relocate the shared seam
vertex" — equivalent only while the seam stays shared. (2) A relocation
that should change which triangles are kept cannot: the keep has happened.
The §4.3.3 Case-IV rule-out (a phantom overlap the optimization proves
absent) is the paper mechanism this order disables — the structural reason
behind C0117 (cleanup §2a) and N68. (3) Every repair pass downstream of
Stage 4 operates on a classified submesh the paper never has.

**Ledger state before this entry.** N2's "trusts the sidecar-trimmed mesh"
described the order without recording it as a deviation.

**Remediation.** Design spec `specs/yang_442_classify_after_update.md`
(2026-10-17): the order is observable only where a pass changes the patch
structure — the Case-IV rule-out, a loop-deleting §4.5.3 collapse, a
relocation across a third surface — so I1 carries the labels through Stage 4
(byte-identical), I3 runs Stage 4 on the full arrangement and keeps after
it, I2 lands the rule-out with §4.5.2 locality. N81's three §4.4.1 sites and
N68 depend on it. Matrix: pipeline-order section
steps 4–6, `s44 F1`, `s43 F2`.

**Progress (2026-10-27) — I1 landed (plumbing, byte-identical).** `TriangleSideLabel`
(`cherchi_patch: u32`, `inside: [bool; 2]`, `surface: [bool; 2]`) and
`TriangleSideLabelMap` (`crates/yang-rs/src/brep.rs`) are constructed 1:1 from
`orig_tri` in `boolean_once` (`crates/yang-rs/src/boolean.rs`) — kept separate
from `TriangleAttribution` so the flood-fill key is untouched — and threaded in
lockstep with `mesh.tris` and `TriangleAttributionMap` across every Stage-4/5
mutator (`apply_rebuild_batch`, `transit_emission_write`, `collapse_vertex`,
`retriangulate_collapsed_fan_regions` / `repair_fan_cluster`,
`remove_doubled_membranes` — and, until their 2026-10-30 retirement into
`update_patches_ex`, `resolve_simple_degenerate_split` and
`resolve_mutual_degenerate_pair` — plus 1:1 length assertions across
`split_pinch_vertices` and `compact_unreferenced_verts`). At the Stage-4
hand-off right before `emit_topology` (`crates/yang-rs/src/stage5_topology.rs`),
`debug_assert_eq!` verifies 1:1 lockstep and that `side_labels.keep_set(op)`
re-derives today's kept set `(0..mesh.tris.len())` identically. Pinned in
`crates/yang-rs/src/tests_unit/s442_side_labels.rs`; debug suites green
(`yang-rs`: 1521 passed / 0 failed / 8 ignored across 76 targets; `kernel-v2`:
869 passed / 0 failed / 10 ignored across 82 targets) and canonical release
corpus byte-identical (`360C / 0W / 9E / 5EE / 0T` over 374, 0 moved cases,
wall `928.7s` vs `~930s`). Classification order itself remains unchanged until
I3.

**Progress (2026-10-27) — Pre-I3 cost measurement completed.** Timed Stage 4 and
counted full-arrangement (`la tris`) vs Stage-4 entry (`tris=...`) triangles at
`cae429f2` (`ASSAY_JOBS=1`, `ASSAY_CASE_TIMEOUT_SECS=900`,
`YANG_STAGE_TIME_PROBE=1`, `YANG_KEEP_PROBE=1`, `--release single_case`) across
six cases spanning sizes (full table in
`specs/yang_442_classify_after_update.md` §5):
- `C0058` (`56.84s`): `la tris 344 kept 204` (`tris=204`, `1.69×`), `s4_emit=0.02s` (`total=0.05s s2=0.03`).
- `P0003` (`0.45s`): natural `la tris 584 kept 96` (`tris=96`, `6.08×`), `iter 0 k=2` `la tris 1788 kept 142` (`tris=142`, `12.59×`), `s4_emit=0.00s` (`total=0.02s` / `0.04s`).
- `P0053` (`8.33s`): natural `la tris 4740 kept 3058` (`1.55×`, STOP `0.55s`), `iter 0 k=2` `la tris 4792 kept 3062` (`1.56×`, STOP `0.56s`), `iter 1 k=2` `la tris 5136 kept 3196` (`tris=3196`, `1.61×`, `total=3.46s s2=0.40 s4_emit=2.96`, `[s4-lap]` passes `≤ 0.01s` each).
- `R0085` (`250.44s`, 2 replays): Op 1 natural `la tris 33395 kept 27467` (`tris=26838`, `1.24×`, `before-3c-merge 7.11s/9.15s`, STOP `32.71s/37.42s`); Op 1 `iter 0 k=8` `la tris 143800 kept 137214` (`tris=136484`, `1.05×`, `s4_emit=5.47s/7.15s`, `before-3c-merge 3.85s/4.94s`); Op 2 `la tris 25968 kept 19770` (`tris=19230`, `1.35×`, `s4_emit=2.50s/2.49s`, `total=46.12s/47.55s` dominated by `pre_s2=28.43s/29.69s` + `s2=13.21s/13.40s`).
- `R0044` (`430.91s`): natural `la tris 102588 kept 100212` (`tris=100212`, `1.024×`, `before-3c-merge 23.91s`, STOP `26.62s`); `iter 0 k=4` `la tris 403684 kept 396142` (`tris=396142`, `1.019×`, `s4_emit=71.87s`, `before-3c-merge 61.46s 441-update 2.07s before-transit 1.42s`); `iter 1 k=2` `la tris 804340 kept 789910` (`tris=789910`, `1.018×`, `s4_emit=114.18s`, `before-3c-merge 81.70s 441-update 8.56s before-transit 4.07s`). Even at $O(T^2)$ (`1.037×`), `R0044` adds `< 9s` (`~439s` vs `900s` budget).
- `F0067` (`547.56s`, 2 replays): Ops 1–8 `la tris 72..11108` (`s4_emit ≤ 0.17s`); Op 9 (`natural` + `iter 0..3 k=2`) `la tris 15450..17158 kept 15450..17158` (`tris=13544..15052` after `1906..2106` overlap-sheet membrane drops, `1.14×`), `s4_emit=0.54..1.23s` out of `total=42.92..58.64s` (`s2=29.66..40.89s`). I3 is well within the `900s` corpus budget.

**Progress (2026-10-27) — I3a full-arrangement Stage-4 primitives landed (unwired in `boolean_once`, byte-identical) & I3b STOP anchored to F2 (`N2` / `N81`).** Built and unit-pinned the full-arrangement primitives required before flipping `boolean_once`: `TriangleSideLabel` carries `sheet_opposite: Option<bool>` with post-Stage-4 `keep_for_op_with_membrane`, `flip_winding_for_op` (all four `BoolOp`s including `Xor` per Cherchi `booleans.cpp:1506`), `in_operand`, and `operand_winding_reversed` (`crates/yang-rs/src/brep.rs`); `flood_fill_patches_with_side_labels` and `merge_same_plane_patches_with_side_labels` split flood-fill patches by `(attribution, side_label)` across intersection curves (`stage5_topology/patches.rs`, `stage4_correct.rs`); `compute_phase_a_with_side_labels` deduplicates `(InputId, Surface)` per curve edge and resolves `[true, true]` common-surface boundaries (`stage4_correct.rs`); `seam_groups` (`2..=4` owners), `run_construct_passes` (4-holder I1f + per-operand `directed_boundary` postcondition), `run_fold_merge_passes`, `update_patches_ex`, and `corner_transit_apply` generalize 2-owner kept-seam assumptions to 4-owner full-arrangement seams (`stage4_construct.rs`, `stage5_topology/construct.rs`, `stage5_topology/fold_merge.rs`, `stage4_correct/corner_transit.rs`); `collapse_vertex_scoped` and `remove_doubled_membranes_scoped` scope cancellation to exact `TriangleSideLabel` so `A-out` never cancels against `A-in` (`stage4_correct/collapse.rs`, `stage4_relocate.rs`); `resolve_synchronized_degenerate_split` and `detect_arrangement_tangential_contact_verts` / `split_pinch_vertices_scoped` handle 4-way seam splits and tangential pinches; and `check_watertight_2manifold_per_operand` validates each operand shell with CW-complex interior-chord Euler counting (`stage4_relocate.rs`). Pinned by 9 new unit tests (`crates/yang-rs/src/tests_unit/s442_side_labels.rs`, `stage4_construct.rs`; `yang-rs`: `1530 passed; 0 failed; 8 ignored` across 76 targets). Empirical evaluation of `I3b` (`boolean_once` wired on the full arrangement) ran all 76 `yang-rs` targets (`1526 passed; 3 failed; 8 ignored` initially, with `yr10_adversary` `4 passed; 0 failed` and `n2_junction_cluster` `5 passed; 0 failed` after the exact-`TriangleSideLabel` and CW-chord hardenings above, plus `ASSAY_CASE=C0058` `SUPPORTED_CORRECT` in `47.64s`) and all 82 `kernel-v2` test targets (`80/82` targets pass, `865 passed; 4 failed; 10 ignored`), hitting a fourth observability class (`specs/yang_442_classify_after_update.md` §3(d)) caused by `N2` / `N81`: (1) permanent pin `tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points` (`NonManifoldOutput`: pre-CDT `PR-KV9` `41->34` + §4.5.3 `43->34` 2D relabelling folds cross-ellipse triangles onto edge `(34, 77)` with 3 incident triangles inside dropped patch `A-in` before `update_patches` runs); (2) corpus case `R0063` (`SUPPORTED_CORRECT → ERROR` in `8.88s`: `LocalRefinementRequired` at `v=4294967295` / `stage4_correct.rs:6214` when relocated junction `v31` on dropped cutter crease `(177, 175)` between `(B, 1)` and `(B, 5)` leaves a collinear opposite-winding degenerate pair `[177, 175, 31]` / `[31, 175, 177]` that post-hoc `(3d)` unzip cannot split without Fig. 11(a) per-patch CDT); and (3) `b2_pipe`'s 3 `s_bend()` tests (`TessellationFailed`: full-arrangement vertex numbering shifts compact index parity on Bend 1's shared rim `chain 2`, so Stage-5 chain decimation drops the `+π/2` seam foot `(0.3, 0.3, +0.05)`). Per P9/P10 and the STOP rule, `boolean_once` stays on pre-Stage-4 keep until Roadmap F2 (`N2` / `N81`) lands.

**Progress (2026-10-28 / 2026-10-30) — Roadmap F2 Step 1 (`N81` forward-§4.3.4 decimation re-site + vertex-index-free operand-anchored conic merge) clears I3b customer #3 (`b2_pipe`).** Reproducible uncommitted I3b trial setup and command: in `crates/yang-rs/src/boolean.rs`, route the full welded arrangement (`la.mesh`, full-mesh `TriangleAttributionMap`, and `TriangleSideLabel::from_arrangement(&la, t)` for `0..la.mesh.tris.len()`) into `reconstruct_topology_stage4_full_arrangement` (which runs `stage4_relocate_and_correct_ex(..., true)`, `run_construct_passes` / `run_fold_merge_passes`, and `decimate_patch_chains_441(..., true)?` on the full arrangement, then compacts `side_labels.keep_set(op)` and flips winding via `flip_winding_for_op` immediately before `emit_topology`), then run `~/.claude/bin/reserve -c 4 -l "b2_pipe" -- cargo test --release -p kernel-v2 --test b2_pipe` → `17 passed; 0 failed; 0 ignored` in `0.41s` (all three `s_bend()` tests green even with `stage1_tessellate.rs`, `developable.rs`, and `sphere.rs` at `main`; `developable.rs` is retained separately for `boolean_chains::curved_holed_lateral_reentry`, see `N81`). `R0063` (customer #1, Fig. 11(a) crease split, `N2`, sole failure in `smoke_corpus_boundary_categories`) and `tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points` (customer #2, pre-CDT 2D `collapse_vertex` relabelling) remain as expected prior to Step 2 and the pre-CDT 1D/2D split.

**Progress (2026-10-30) — Roadmap F2 Step 2 (`N2` Fig. 11(a) boundary-edge split inside `update_patches_ex`; `4.4-12 DEVIATES → FAITHFUL`) clears I3b customer #1 (`R0063`).** Under the same reproducible uncommitted I3b trial (routing full welded `la.mesh`, full-mesh `TriangleAttributionMap`, and `TriangleSideLabel::from_arrangement_with_sheet(&la, orig_t, so)` into full-arrangement Stage 4 before `keep_for_op_with_membrane(op)` + `flip_winding_for_op(op)`):
1. `ASSAY_CASE=R0063 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture` **converts `ERROR → SUPPORTED_CORRECT` in `4.33s`** (`all checks passed; on_surface: max 5.963e-19 m, rel 3.424e-16`), resolving the opposite-winding collinear crease pair on dropped cutter patches `(B, 1)` / `(B, 5)`.
2. `cargo test --release -p kernel-v2 --test b2_pipe` stays **`17 passed; 0 failed` in `0.37s`**.
3. `cargo test --release -p test-harness --test assay_kv2 smoke_corpus_boundary_categories` advances past `R0063` (`assay_kv2.rs:904`, where it previously aborted) to `F0060` (`:943`, perpendicular equal-radius cylinder Steinmetz cut: `expected SUPPORTED_CORRECT, got SUPPORTED_WRONG — watertight_mesh: 3 unpaired edges out of 11 total (0 boundary, 3 non-manifold); mesh_euler_characteristic: V(3245+2 pinch) - E(9728) + F(6486) = 5 (expected 4 for 2 shell(s))`), exposing a full-arrangement Steinmetz line/point-pinch interaction (`split_pinch_vertices`, `N74`/`N78`), while `cargo test --release -p yang-rs --test tangency_pinch_split c0058_authored_geometry_union_mints_its_tangent_points -- --exact` remains `NonManifoldOutput` (`2.30s`, pre-CDT 2D `collapse_vertex` relabelling).

**Progress (2026-12-09) — the I3b order is in the tree, built and not wired.** `boolean::CLASSIFY_AFTER_UPDATE` (`false`) selects §4.4.2's order (`:574-578`): the whole arrangement through Stage 4, then `stage5_topology::keep_op_triangles_after_update` (keep by side label, the result's winding, the pleat cancellation and the pinch split of the kept mesh, the §4.4.3 shell gate where Stage 4 ran), then the boundary read again. The two coincident-triangle guards ahead of Stage 4 (I6.5 wedge dedup, I6.6 pleat) are scoped to one side on the whole arrangement. Off, the production path is unchanged: corpus `results.json` identical. Switched on (`specs/yang_442_classify_after_update.md` §6): corpus 356C / 1W / 12E / 5EE for 360C / 0W / 9E / 5EE — F0060 WRONG (the line pinch on the whole arrangement), R0061 (a folded patch of the dropped side the update's boundary walk refuses), P0038 (a zero-area triangle of the dropped side) and F0055 (the boundary read from the refined mesh; the dip the owner holds) loud; the C0058 pin read to a removed curve point left as an interior vertex of the one patch whose triangles around it do not cancel. On that pin's pair today's order fails `B − A` (`NonManifoldOutput`, cause unread). Pins: `tests_unit/s442_classify_after_update.rs`. Same day: the C0058 pin's vertex is answered in the §4.5.3 sweep (N29's 2026-12-09 amendment; spec §6.1); the corpus with the order flipped is still those four. Then R0061 (spec §6.2): the per-operand shell gate's failure site was read with a plain edge count where the gate counts a diagonal two patches each cross as two, so a refused shell named no face and the §4.5.2 loop had nothing to refine; the site is read with the gate's count (`failures::euler_sites_with_patch_labels`, reached only on the unwired order) and R0061 is CORRECT there. Then P0038 (spec §6.3): a same-point merge of a curve's two ends left its one point between them, on the ruling, and a zero-area triangle on the dropped side — a defect of today's order too (`A ∩ B` of the same operands); answered by N29's reading at the merge. With the order flipped the corpus reads 358C / 1W / 10E / 5EE: F0060 and F0055. The two native tests the flip changes are read (spec §6.5): the curve-domain certificate (T9, N107) was read on Stage 4's typing, where an edge of one operand's crease lying in a face of the other carries three surfaces and no curve, so the flipped order passed `s43_curve_domain`'s nine-face union with an empty failure set; on that order the certificate is read on the kept mesh, from emission's typing, and all 72 phases build (pin `a_curve_on_an_operands_own_rim_is_held_to_its_faces_after_the_keep`; flipped corpus unchanged, 358C / 1W / 10E / 5EE). `m8_disc_coplanar`'s loud subtract builds B unchanged under the flip, the body its own text waits for; its pin is restated with the flip. F0060's line pinch is read (spec §6.4): on the whole arrangement a tangent line is interior to a patch of each operand (both of an operand's triangles on it carry one label), so the same-point merge and the §4.4.1 rebuild remove its points and leave one edge that one operand covers four times, before the post-keep split can pair the sheets; the sheets must exist before that merge. How they are made (split at entry where the op keeps the line's four triangles, or split from the labels for every op and weld back after the keep) is put to the owner, unsigned. The mock arrangements of `yr8`–`yr23` now hold both operands' closed shells, labelled as a backend labels them (spec §6.6); most cylinder and cone mocks were the boundary of `A ∩ B` fed as `A ∪ B` and now run `Intersect`. The θ = α parabola and hyperbola mocks, whose arc stopped short of the cone's base, are rebuilt as the whole arrangement (`cone ∩ box` / `cone − box`). With the order flipped the yang-rs suite fails 2 (was 87): the constant's own pin and `m8_disc_coplanar`, both changed with the flip.

**Progress (2026-12-10) — F0060's line pinch on the whole arrangement, built on the owner's option 1** (spec `yang_442_classify_after_update.md` §6.4). At Stage-4 entry the line-pinch split runs on the whole arrangement where `op` keeps all four triangles of a certified four-triangle edge, the certificate read in the result's winding (`stage4_relocate::split_kept_line_pinches`, `edge_pinch_sheets_wound`); a vertex with an edge carrying kept and dropped triangles (a line's end, on a crossing curve) is left to the point split after the keep, because the update must sample a crossing once and the dropped patch at a line's end touches both sheets. The per-operand shell gate reads a pinch vertex's copies as one point. After the keep, at recorded tangent-line vertices only, a four-triangle edge of ONE operand pairs by patch (`edge_pinch_sheets_by_patch`): the merge of a line end's twins folds the two sides of an operand's own tangent ruling into one edge. Both are needed for F0060 (entry split alone: ERROR; patch pairing alone: WRONG). Reached only with the constant on; today's order unchanged (yang-rs 1,571 / 0). Flipped: corpus **359C / 0W / 10E / 5EE** — the held figure less F0055, the named dip; F0060 CORRECT. Flipped yang-rs suite 1,568 / 3: the constant's own pin, `m8_disc_coplanar`'s, and the new pin's classify-first half, all restated in the flip commit. Pin `a_line_pinch_the_op_keeps_is_split_before_the_merges_on_the_whole_arrangement`. On the pin's subtract the flipped mesh is coarser by the bottom line (fans inside d_ε) and keeps three zero-area triangles and two extra points on that line (42 edges against 36): recorded, not a WRONG (§6.4 "What remains").

**Progress (2026-12-10) — wired.** `boolean::CLASSIFY_AFTER_UPDATE` = `true`: every boolean sends the whole welded arrangement through Stage 4 (§4.3 optimization and the §4.4.1 update of both meshes) and keeps the op's triangles after it (`stage5_topology::keep_op_triangles_after_update`), the paper's order (`:574-578`). Three pins restated with it: the constant's own (`classify_after_update_agrees_with_classify_first_on_plain_crossings`, classify-first now behind the test-only `ClassifyFirst` guard), F0060's pin's classify-first half, and `m8_disc_coplanar`'s subtract, renamed `disc_disc_crossing_subtract_leaves_b_unchanged` (B returned: three faces, outward, side vertices on the cylinder). Measured on the flip commit's tree: rewrite tier pass; corpus **359C / 0W / 10E / 5EE / 0T** — the held 360C / 0W / 9E / 5EE less F0055, the named dip the owner took with the flip (2026-12-09; its cause, the boundary read before the §4.3.4 refinement, is gate 3.7's, spec `yang_f2_fig11b_cdt_input_merge.md` §8.29); always-on harness 689 / 0; rigid-motion sweep 1,385 OK / 102 ERR / 9 DIFF against 1,386 / 104 / 6, five cases move: P0055 motion 2 and R0046 motion 3 ERR → OK; F0055 the dip (its unmoved reference now loud, so motions 0–1 read DIFF against it); C0043 motion 0 OK → ERR (loud: B's discs, dropped by the union, are now updated before the keep and the §4.5.2 loop exhausts on a relocation region where the coplanar caps meet the tangent wall, `LocalRefinementRequired` on faces A0, B0, B2 — motion 3 was already loud on today's order; F3's locality); F0060 motion 2 ERR → DIFF (3 bodies for 4, total exact volume equal to 1e-9, `geo` 2.8e-4: the line split after the keep pairs each operand's two sheets, so two pieces that touch along the tangent line are one body whose operand surfaces run across the line; the unmoved build pairs them per piece — one solid, two readings of the same line contact; recorded under N74, not a WRONG). Spec `yang_442_classify_after_update.md` §6.7.

**State: RESOLVED (2026-12-10, the flip).** Found 2026-10-16; I1, the cost measurement and I3a primitives 2026-10-27; I3b built 2026-12-09; F0060's line pinch on the owner's option 1 and wired 2026-12-10. Left with other milestones: F0055 (gate 3.7), C0043 motion 0 (F3), F0060 motion 2's body count (N74), the F0060 pin's zero-area subtract triangles (F6), and two contact-matrix runs the flip turned from CORRECT to loud errors — `cm_05_cylinder_cylinder_edgeinface_through_intersect` and `cm_10_cone_sphere_edgeinface_through_intersect`, an edge of one operand lying in a face of the other, F0055's class under gate 3.7 (bisected 2026-12-30, `docs/yang_tail_triage.md`).

**Recorded 2027-01-01 (design review 2027-01-01 D3): the keep step passes a
coincident kept pair the I6 guard would stop.** `keep_op_triangles_after_update`
calls `cancel_subresolution_pleats` and drops its `Err` — the pair its own
contract says "must stay loud" (`boolean.rs`, the I6 guard, which the
arrangement-side call site turns into `NonManifoldInput`). Measured by making
it loud for one corpus run: exactly one case moves, **P0036** CORRECT →
ERROR. Its pair is kept triangle `[40, 43, 8]` (on A's face 2, outside B)
against `[8, 43, 40]` (on B's face 2, inside A): one vertex triple, opposite
windings, a needle about 2.1e-4 long and 1e-6 high — six orders above the
pleat band `TAU_WORK·(1 + scale)`, so not a rounding image. The case reads
CORRECT under every oracle with the pair kept, so something after the keep
absorbs it; what does was not traced. The stop was NOT landed: it is a
named dip that is the owner's to take, and the pair may be a contact the
classification should resolve rather than an input fault. **State: OPEN
question under N80** (no debt-count change until it is adjudicated).

### N81 — Within Stage 4 the §4.3 point removals and the Case-IV rule-out run after §4.5.3 and §4.4.1, and §4.4.1 runs in three places (matrix O-2)

**Paper.** §4.3.3 (`:527-536`): point removal and the Case-IV rule-out are
part of optimization, before trimming. §4.4.1 (`:546-571`) is one update.

**Implementation.** The §4.3 close-point removals and the Case-IV rule-out
(`stage4_correct.rs:14274`, `:12975`; `stage5_topology.rs:4925`) run after
the §4.5.3 sweep and after `update_patches`. §4.4.1 itself happens in three
places: `update_patches`, the construct pass
(`stage5_topology.rs:844`), and the Stage-5 seam merge and decimation.

**Remediation.** Folds into N80's spec and cleanup Phase 2b/2c (one per-patch
CDT update after 1D §4.3/§4.5.3 polyline cleanup, retiring pre-CDT 2D
`collapse_vertex` relabelling, ~~post-hoc `(3d)` unzip~~ *(retired 2026-10-30,
`4.4-12 → FAITHFUL`)*, and ~~Stage-5 index-parity chain decimation~~ *(re-sited
2026-10-28/30)* — measured 2026-10-27 as a prerequisite before N80's `I3b`
`boolean_once` flip; see `specs/yang_442_classify_after_update.md` §3(d)).

**Progress (2026-10-28 / 2026-10-30) — Stage-5 polyline chain decimation re-sited into §4.4.1 (`stage4_chain_decimate`, forward §4.3.4), operand-anchored `stage5_seam_merge` made vertex-index-free, bundled Stage-1/`kernel-v2` chart edits dropped, class-(b) elision ledgered (`N105`), and retained index rule (open debt) recorded on `0`-operand-vertex closed intersection circles (`R0021`).**
1. `crates/yang-rs/src/stage5_chain_decimate.rs` is deleted and replaced by `crates/yang-rs/src/stage4_chain_decimate.rs::decimate_patch_chains_441` (called at `stage5_topology.rs:1035` before `emit_topology`), applying §4.3.4 (`refs/text/yang2025_hybrid_boolean.txt:575-593`) **forward** from chain endpoints (`kept_positions`: `l = |p_a - p_b| < d_p·10³` and every interior sample `k ∈ (i, j)` within `h < d_p·10²`, `α < π/18` on class-(a) intersection runs, or `TAU_WORK·(1+scale)` collinearity on class-(b) straight operand-edge runs ledgered as **N105**). Open-chain decimation is independent of walk direction; closed runs split at surviving authored operand `BRepVertex`es when present, retaining a world-frame `point_cmp` start-sample tie-breaker (+ farthest-chord antipode) as open debt only on `0`-operand-vertex closed loops. `Surface::Sphere` patches have no `SurfaceChart` (`4.4-09`) and are counted under `DecimateStats::declined_sphere_unsupported` without decimating (a stated regression vs deleted `stage5_chain_decimate.rs`); non-fatal declines are counted on `DecimateStats` while invariant violations raise `YangError::Stage4ChainDecimateFailed` (`s434_chain_decimate` `13/13` pins; **N58** reopened 2026-10-30 so `repair_fan_cluster`'s reverse triple-drop and `decimate_patch_chains_441`'s decimation-vs-insertion / sphere / `point_cmp` residues are tracked honestly).
2. `merge_conic_seam_runs_with_operand_verts` (`crates/yang-rs/src/stage5_seam_merge.rs`) preserves operand `BRepVertex` seam anchors when `>= 2` operand vertices lie on a conic (`b2_pipe::s_bend`'s 4-arc `SeamForm` torus rims and `R0021`'s 4-arc top cap) and anchors single-seam-foot (`1`-operand-vertex) closed `2π` rims at that exact operand vertex oriented by `conic_param` (`signed < 0.0`), with open runs oriented by `point_cmp` (`stage5_seam_merge` 12/12 active pins including `open_run_piece_boundaries_are_invariant_under_vertex_renumbering`, `closed_ring_preserves_operand_seam_anchor_across_vertex_permutations`, and `closed_single_anchor_ring_is_invariant_under_vertex_permutation`). Previously bundled edits in `stage1_tessellate.rs` (`open_curved_arc_twin_maps`) and `kernel-v2` `sphere.rs` were reverted to `main` (zero customers across `yang-rs`, `kernel-v2`, `b2_pipe`, and the 374-case corpus). By contrast, `kernel-v2` `developable.rs:471` IS required by `boolean_chains::curved_holed_lateral_reentry` (reverting `developable.rs` fails `v1 = 8.877923989677653, v2 = 8.698015991659124`, `|v1 - v2 - 0.18| = 9.20e-5 > 1e-9` because `outer_loop` vs `inner_loops` flips on the untouched holed cylinder wall when the decimated window loop ties the 4-arc rims; `b2_pipe` alone passed `17/17` without it): updated 2026-10-30 to use `Result` throughout (loud Pass-1 errors on `Curve::Circle`, `< 2` edges, and on-axis vertices — zero silent `None` fallback), accurate off-axis comment, and red-first unit pin `pinched_ring_patch_tests::holed_barrel_unroll_is_invariant_under_loop_swap_and_rejects_circle_loudly`.
3. **A closed intersection circle with no operand vertex is cut from its first point by position (2026-12-05).** `canonical_closed_chain` (`stage5_seam_merge.rs`) takes every vertex of such a run as a candidate start and the first by `point_cmp`, traversed the positive way round the canonical curve, as it does among the operand vertices of an anchored run; the `u32` `min_by_key` rule is deleted and the pin `closed_unanchored_ring_is_invariant_under_vertex_permutation` runs. `R0021`, which held the rule back in October, is CORRECT with it: the `volume_composition` oracle has since been given its own tessellation tolerance and a band measured from both sides' grid residuals, and reads `rel = 8.4e-5` against `band = 2.1e-4`. Corpus 360C / 0W / 9E / 5EE / 0T with no category move (17 detail strings moved); rotation sweep 1,386 OK / 104 ERR / 6 DIFF from 1,385 / 103 / 8 — `R0057` motion 0 from a quietly different body to the reference's, `F0094` motion 0 from a quietly different body to a named stop (kernel-v2's self-intersection gate; N108). `merge_conic_seam_runs` itself remains in §4.4.2 output restoration (`N60`), and `N81` stays **OPEN** for pre-CDT 2D relabelling, §4.3 optimization order, and construct/fold-merge consolidation.
4. **The conic seam merge stays at emission (owner, 2026-12-09).** The roadmap's F2 item asked for `merge_conic_seam_runs` to be re-sited into §4.4.1. §4.4.2 has the boundary curves "collected and mapped back to the parametric surfaces by fitting the curve in the parametric domain" (`:593-595`) after the meshes are trimmed and classified: the merge of mesh runs into one conic edge is that restoration, a step of emission and not of the update. Put to the owner with that cite and the recommendation to close the item with the merge where it is; accepted (owner, 2026-12-09: "yeah, I accept your recommendations", in answer to four questions put in prose with their paper cites). Polyline decimation, which is §4.3.4's, is in Stage 4 (item 1).
5. **An open run that sweeps one whole turn is one circle (2026-12-31).** §4.4.2 restores every boundary curve ("collected and mapped back to the parametric surfaces by fitting the curve in the parametric domain", `:593-595`); it has no case in which a curve is left as the mesh's segments. `decide_run` declined an open run whose sweep reached 2π as non-monotone. A circle pinched at one point is such a run: it leaves one copy of the pinch vertex and arrives at the other a whole turn later (C0056 moved rigidly — the rim of a blind hole touching the rim of the cylinder it is cut in). Declined, the rim went to `kernel-v2` as 7,852 one-segment arcs, and the cap's render refused it (`ring rejected by CDT`, rotation sweep motion 0; the unmoved document declines two such runs of 13 and 15 segments, which its render takes). The run is now declined only past a turn (`total > 2π + 1e-6`, the closed run's own tolerance), where it laps itself. Pin: `stage5_seam_merge::tests::open_run_of_one_whole_turn_between_two_copies_of_a_pinch_vertex_merges`; the moved build is pinned in `rigid_motion_sweep::a_hole_tangent_to_its_cylinder_moved_rigidly_is_the_unmoved_body` together with the two `kernel-v2` render rules it then reaches (a circle's samples in the pool of a circle it touches; the step of a tangent sheet measured). No state change: N81 is as it was.

**Landed (2026-11-30) — the §4.3.4 refinement is made in Stage 4, ahead of
the update.** §4.3.4 (`:575-593`) refines the optimized intersection line
ahead of the §4.4.1 update. `stage4_correct/refine.rs::refine_intersection_curves`
is called in `stage4_relocate_and_correct_inner` after the §4.3.3 removals
and the §4.5.3 sweep, right before `update_patches_ex`: every mesh edge that
carries a `Circle` or an `Ellipse` takes the paper's midpoints and is split,
each triangle on it becoming a fan from its opposite vertex, and the update
triangulates the patches against the refined curve. Each new point is
recorded with its curve parameter and emitted as a point of its B-Rep edge,
like a relocated point. There is no limit on the points of an edge. The
construct pass's limit of 4,096 was binding — one edge takes up to 13,226
points on the corpus and 17,611 on the rotation sweep — and an edge over it
stayed unrefined beside refined neighbours with nothing said.

Open under this entry after the landing:

1. **A curve with no periodic parameter is not refined:** an edge on a
   parabola, a hyperbola or a degree-4 curve is left as the relocation made
   it (`YANG_REPAIR_CENSUS` `s434_refine_curve_not_periodic`: 33,569 edges
   over the Stage-4 runs of 67 corpus cases, 138,167 over 338 lines of the
   rotation sweep). Roadmap F4, "§4.3.4 refinement for every curve".
2. **An edge of a circle or an ellipse whose points have no parameter on it
   is left as it is** and counted (`s434_refine_edge_declined`), not
   stopped: none on the corpus, the rotation sweep or seed 6.
3. **The refinement is made after the §4.5.3 sweep.** The paper does not
   say on which side of the removal of reversed points it runs; made before
   it, the midpoints of an out-of-order pair would be points of the
   backtrack. A reading, signed by the owner 2026-11-30 ("approved,
   continue", in reply to the reading put in prose with the cite).
4. **One site.** The construct pass's own refinement is deleted
   (2026-11-30, spec §8.23): with Stage 4 refining every conic edge it
   refined no conic on the corpus (204 before), the rotation sweep (903
   before), seed 6 or the kernel test suites. `refine_conic_chain` takes no
   limit on the points it inserts. The pass is the line collapse alone.
5. **Cost.** `l < d_p·10³` puts about 12,000 points on a circle of radius 1,
   and the patch CDT is slow on them. Per case the wiring cost far more
   than the corpus run's wall time showed (540 s for 445 s on 12 jobs):
   P0061 went from 9.6 s to 222.8 s release, P0062 5.5 s to 105.7 s,
   P0029, P0028 and P0031 to 71–79 s, and CI's smoke gate timed out on
   P0061 two pushes later; five pins left that gate (97ea4387). Measured
   (spec §8.25): the time was the construct pass's line collapse forcing
   two long straight boundary edges through a finished triangulation of
   30,000 points, 7 s an edge inside the CDT library, a dozen times a
   build. Since 2026-12-01 `cdt_with_interior_constraints` adds each
   boundary edge as its second end goes in: P0061 takes 63 s, P0062 35 s,
   and no result on the corpus, the rotation sweep or seed 6 changes. Still
   slow: the insertion of a row of points marched along another (P0028,
   P0029, P0031, the debug suites — rewrite tier 1,244 s for 413 s before
   the wiring, CI's `test` job 87 of 120 minutes). Slow and correct first
   (N67); the debug builds of the kernel crates are optimized and the patch
   chart's seam search tries its candidates shortest first (spec §8.21).
6. **One natural run fails that did not.** F0072's union was adopted from
   its natural run; with the refinement that run has 21 illegal
   intersections (crossing cycles and folds on three plane patches), the
   §4.5.2 loop refines twice and the result is adopted, CORRECT. The
   update census (spec §8.24) shows no other case changing its number of
   runs; crossing-cycle refusals rise in six cases and d(T) refusals fall
   in 17. Each fold is a junction the relocation moved out along a
   crease of the other operand, past two vertices of that crease (from a
   circle's chord onto the circle, more than 1.28 mm); the update's
   Fig. 11(a) chain reading takes one passed vertex and declines two. The
   relocation makes it, ahead of the refinement in the same run; the
   build's operand is an earlier result the refinement tessellates
   otherwise, which was not verified as the reason the run passed before
   (spec §8.24).

Measured (spec `specs/yang_f2_fig11b_cdt_input_merge.md` §8.22): corpus
360C / 0W / 9E / 5EE / 0T, 60 detail strings differing; rotation sweep
1,385 OK / 103 ERR / 8 DIFF for 1,386 / 102 / 8 — one line lost, C0056
under motion 0; seed 6 189C / 9E / 2T with no document's category or
signature moving. C0056 under motion 0 stops in kernel-v2's render
tessellation, not in the boolean: its result has a face whose hole meets
the outer loop at one point, the chord polygons of the two loops cross
beside that point once the hole's circle is refined, and the CDT refuses
the ring (`TessellationFailed { FaceId(7), "ring rejected by CDT" }`).
C0056 under motions 1 and 2 stops with that error before the landing. It is
a customer of gate 3.7's contact matrix and of emission (F6) — and the
contact matrix holds the same class since this landing:
`cm_05_cylinder_cylinder_tangentcurve_internal_union`, CORRECT before it
and `TessellationFailed { FaceId(6), "ring rejected by CDT" }` from it on
(bisected 2026-12-30, `docs/yang_tail_triage.md`). One STEP
fixture moved (`step-import/tests/fixtures/analytic/drilled_block.step`,
regenerated): the same seven faces, the bore's two circles cut at another
point — where a closed circle with no vertex of an input on it is cut is
read from the ring's samples (item 3 of the 2026-10-28/30 progress above,
open), and the ring has other samples now.

**Measured (2026-11-26) — where the §4.3.3 removal is made today.** A
print-only census of every pair of points that are one point within roundoff
(`stage4_fig11b::census` at `after-reloc`, `before-453-sweep`, `before-3c`,
`before-441-update`; spec `specs/yang_f2_fig11b_cdt_input_merge.md` §8.5),
per Stage-4 run. Of 280 pairs of two intersection points on the same faces
that the relocation leaves on the corpus (880 over the rotation sweep), 42
(250) are merged by the passes ahead of the §4.5.3 sweep — the PR-KV9
junction-twin collapse (N121), the moved × minted weld, the beyond-corner
trim (N112) — 238 (597) by the N55 scan or the N47 weld behind the sweep,
and 0 (21) reach the update and the sub-τ collapse. The sweep itself takes
almost none of them, but it takes 12 of the 36 Fig. 11(b) pairs on the
corpus and 78 of 179 over the sweep: an operand vertex and the relocated
intersection point beside it have no order along their curve at that
distance, and §4.5.3's rule removes one as a reversal. So one statement of
§4.3.3 is made in three places and one figure of §4.4.1 in two, each by a
different rule and survivor. The remediation is unchanged; its first step is
to form the same-point classes once, when the relocation is done, and let
every later reader see each class as one point (spec §8.4 item 4). Since
2026-11-26 the place behind the sweep is one order-free merge of the classes
(N55 amendment, spec §8.6) and no class reaches the update; since
2026-11-28 that merge is made first, right after the relocation (below),
and the numbers of this paragraph are those of the state before it.

**The sweep's curves (2026-11-28; spec §8.8–§8.9).** The §4.5.3 sweep walks
each curve as a CHAIN of mesh edges (`stage4_correct/reversal.rs::curve_chains`):
the run of boundary edges one set of patches shares, between the vertices
where that set has one edge or more than two, read again after every
removal. The patches, the edge incidence and the typed curves are Phase A's
(the same flood fill, coplanar merge and `build_intersection_curves`); an
edge bounds a patch when the patch's triangles along it do not cancel in
direction. The sweep walks no patch boundary as a loop: before 2026-11-28 it
recomputed Phase A per removal and walked every patch's boundary cycle, so a
patch whose boundary was not a loop — folded by the very reversal to be
corrected — stopped it with `NonManifoldOutput` before any point was tested.
The chains beside the intersection curves, on one operand's own edges, are
read too: the two overtake arms act there (N89 item 6). The full
arrangement (N80, not the production path) takes the same reading, held by
the yang-rs suites alone. Measured against
the commit before it: yang-rs 1,544 passed; corpus 360C/0W/9E/5EE/0T held,
three detail strings; rotation sweep 1,383 OK / 102 ERR for 1,379 / 106
(C0058 once and P0020 three times go ERR → OK, 11 lines differ in hash or
mesh volume only, none worse). On the corpus 138 of
the 179 cases that reach the sweep make the same removals in the same
order, 31 the same removals in another order or under another test, 5 the
same number at other points (the chain is walked from its other end, and
"remove its next point" takes the other side: P0029, P0044, R0016, R0050,
R0070), and 5 make more (P0020, P0053, R0061, P0055, P0007): in the first
four the extra ones are 58, 23, 18 and 3 reversed points on one mesh each
that the patch-loop walk had refused; P0007 is the walk direction.
`stage4_chains::IntersectionEdges` — the chain of intersection edges per
(face of A, face of B) — is the print-only census reading beside it
(`YANG_CHAIN_CENSUS`): every test removal is at an interior point of such a
chain (2,376 of 2,376 on the corpus; 11,868 of 11,899 over the rotation
sweep, the rest on C0043). A chain of intersection edges is walked the way
its curve's tangent `n_A × n_B` points (N29 amendment of 2026-11-28, a
reading of `:736-742`, signed by the owner the same day); the chains come in the order of their
patch sets, and one with no tangent is walked from its lowest-numbered end.

**The classes merged right after the relocation (2026-11-28; spec §8.10).**
`merge_same_point_classes` (`stage4_correct.rs`) runs as soon as the
relocation is done — ahead of the junction-twin collapse (N121), the moved ×
minted weld, the beyond-corner trim (N112) and the §4.5.3 sweep — and again
ahead of the update, where it ran alone before. A Stage-1 minted junction
outranks every other member as survivor. So §4.3.3's removal is made in
optimization, before §4.5.3 reads the curves, for the pairs the relocation
leaves: on the corpus 334 merges after the relocation and 33 ahead of the
update (classes formed by the collapses in between), and 3 classes at the
sweep's entry for 284. Measured against the commit before: yang-rs 1,545
passed; corpus 360C/0W/9E/5EE/0T with `results.json` byte-identical;
rotation sweep 1,383 OK / 102 ERR with no line changing status (6 differ in
mesh hash); the sweep's overtake arms make 71 removals for 85 (306 for 394
over the rotation sweep) and its tests 2,375 for 2,376. Tried 2026-11-26 on the sweep that
walked patch loops, the same merge turned P0053 into a loud ERROR — the
sweep stopped on a patch its own removal had folded; on the chain walk
(paragraph above) P0053 is CORRECT. Still made elsewhere: the moved ×
minted weld 29 vertices in seven corpus cases (next paragraph) and the
second class merge the 33.

**What the passes between that merge and the sweep take (2026-11-28; spec
§8.11).** Read per pair (`weld-pair`, `entry-pinch-split` lines of
`YANG_FIG11B_CENSUS`) and by switching each pass off in one binary (the
switches are deleted):

- *The PR-KV9 junction-twin collapse is deleted (N121 RESOLVED).* Its 8
  corpus vertices were two populations. In F0058 and F0060 it merged the two
  copies of a point pinch that the Stage-4 ENTRY split had made minutes
  before, and the (4a2) split separated them again; with the collapse off,
  F0058's entry copies reached kernel-v2 as one non-manifold vertex (the
  only corpus or sweep case that moved). The entry call now separates the
  vertices of a line pinch only (`split_pinch_vertices_with_bounds`,
  `edge_pinch = true`; spec `yang_tangency_pinch_split.md` §0a), so a point
  pinch is one vertex through Stage 4. In F0059 it merged two pairs of
  junction vertices at bit-identical positions that no mesh edge joins; they
  are one same-point class since the classes read the intersection loop
  (N55).
- *The moved × minted weld is deleted* (the N47 weld's call ahead of the
  sweep). Off with nothing else changed, C0058 turned into an ERROR under
  all four rotations and
  `c0058_authored_geometry_union_mints_its_tangent_points` failed
  (`SsiRefinementFailed … AmbiguousCurve` inside the sweep, on an edge
  between a minted tangent point and a relocated point at the same
  position). 22 of its 28 corpus pairs were one point within roundoff that
  no mesh edge joins — §4.3.3's "another point on the same loop" — and the
  same-point classes take those now, read along the intersection loop
  (N55, amendment 2026-11-28; spec §8.12). The other 6 (P0007, P0017) are
  1e-8 to 1e-7 apart, the band of N47; the weld's call after the sweep,
  which took them next, is deleted too (N47 RESOLVED) and the
  sub-resolution collapse takes the segment between them (N56).
- *The beyond-corner collapse is deleted (N112 RESOLVED).* 427 of its 454
  corpus collapses took a point of the mesh intersection that was past the
  mint's plane before it was relocated; the other 27 were steps that left
  their face, and those are reversed points of the §4.5.3 sweep (R0061) or a
  failure the §4.5.2 loop refines (P0005). Off, no corpus result and no
  rotation-sweep status moved.

- *The removal at the model tolerance is made in optimization (N56,
  2026-11-29).* The sub-resolution collapse ran at Stage 5, after the sweep
  and after the update. For a build that enters Stage 4 it now runs right
  after the class merge (`remove_model_tolerance_curve_points`); corpus
  `results.json` byte-identical and no rotation-sweep status moved (spec
  `yang_f2_fig11b_cdt_input_merge.md` §8.16).

Between the relocation and the §4.5.3 sweep run §4.3.3's two removals — the
same-point class merge and the removal at the model tolerance — and nothing
else.

**State: OPEN** (found 2026-10-16; polyline decimation re-sited 2026-10-28 and switched to forward §4.3.4 2026-10-30).

### N82 — Exact junction vertices are minted at Stage 1, before the arrangement (matrix O-3)

**Paper.** §4.4.1 (`:546-571`) identifies the vertices where intersection
curves meet boundary curves AFTER optimization; §4.1 discretizes each patch
from its own boundary (`:397-402`).

**Implementation.** Three Stage-1 producers insert exact junction points as
rim samples before Stage 2: the rim-junction insertion (`boolean.rs:1197`
"Increment 2", `boolean/rim_junction.rs` `rim_junction_overrides`), the P3a
conformal junction sampling (`boolean.rs:1091`) and the tangent boost
(`boolean.rs:1104`). They appear only as an N2 "partial remediation" bullet
and are absent from the cleanup's substitution table.

**Remediation.** Cleanup §2 gains rows for the three; each retires into the
§4.4.1 update once it identifies the junctions itself. *2026-10-27 (roadmap F4
Step 2b):* the cylinder × cylinder 0D point-tangency closed form
`cyl_cyl_tangent_points` (`boolean/tangency.rs`) is retired and deleted,
replaced by mesh-seeded §4.3 parametric Newton
(`stage4_tangency::discover_operand_pair_tangent_points_newton`); the Stage-1
canonical-tube ruling carrier (`tangent_point_face_overrides` + 1D parallel
`mint_generator` / `mint_crossing_rulings`) remains under F2 until §4.4.1
post-optimization mesh updating owns it. **State: OPEN** (found 2026-10-16).

*2026-11-14 — a measured cost of the mints (F0076 moved rigidly,
`docs/yang_tail_triage.md`).* The P3a conformal sampling inserts a cylinder's
base rim ∩ wall-plane points as rim samples, and the crease ∩ cylinder points
into the lateral face. When no regular rim sample falls between the two rim
mints (a 12° window against 30° chords: half of all rim phases), the chord
joining them lies IN the wall plane and both operands' meshes carry it. The
meshes then touch along that chord and never cross: the part of the cylinder
outside the wall (a sliver of the base disc and a strip of the lateral) has
no triangle on the outer side of the wall, the arrangement reports a touch,
and T6 has nothing to find — every touching pair's exact pieces lie on one
side of the other's face, because the mints put mesh edges along the crossing
curve itself. Stage 3 then types the chord as wall ∩ cylinder. The paper's
mesh has no such vertex: its Case III is two meshes within d_ε that do not
meet (`:438-448`), which T6 does see. The silent body this produced is now a
§4.5 site (T9, N107); the mints themselves are unchanged and stay under F2.

*2026-12-05 — who needs each mint (measured, nothing removed).* One binary
at `e2687aff` with a temporary switch per producer (deleted after the run),
each producer off alone, on the corpus and on the rotation sweep (4 motions
a case). No variant makes a WRONG on the corpus.

| producer off | corpus (360C / 9E / 5EE with all three on) | rotation sweep (1,386 OK / 104 ERR / 6 DIFF with all three on) |
|---|---|---|
| rim-junction insertion (`rim_junction_overrides`) | 359C / 10E: `F0059` stops at Stage 3, `AmbiguousCurve { candidates: 2, matched: 2 }` on edge (100, 108); 20 detail strings move | `F0059` all four motions loud. `F0060` motion 3 goes from loud to a QUIET body count of 2 where the unmoved build has 4 (volume equal to 13 digits). `R0047` motion 1 goes from loud to OK |
| P3a conformal junction sampling (`junction_stage1_overrides`; the edge-in-plane overrides stay on) | 359C / 10E: `P0029` stops at kernel-v2's self-intersection gate (faces 58 and 68, 5 penetrations); 82 detail strings move | `P0029` motions 0 and 1, `F0057` all four (§4.5.2 loop ends with one `OffSurfaceVertex`), `C0058` motion 0, `F0084` motion 0 (one `IllegalIntersection`) loud. `R0009` all four motions QUIETLY differ from the unmoved build in exact volume, by up to 2e-7 of it; with the mint on they agree to 12 digits. `P0055` motion 2 goes from loud to OK |
| tangent boost (`tangent_generator_rim_overrides`) | 359C / 10E: `C0043` stops at Stage 3, `AmbiguousCurve { candidates: 1, matched: 0 }` on edge (23, 93); `R0038`'s detail string moves | no moved build changes status against the mint-on run: `C0043` motions 0–2 build the same body as before (same hash) and motion 3 is loud in both; `R0038` builds a different mesh and stays OK |

Read: every mint has a corpus customer, so none retires as "no customer".
The boost's removal is one loud case. The other two also change moved builds
quietly — a body count on `F0060` and an exact volume on `R0009` — so their
removal is not a loud dip, and each waits for the update to find the junction
itself: §4.5.1 solves the intersections of the curve with the boundary curve
(Fig. 12(e), `:637`) and §4.4.1 splits the constrained boundary edge at
that point (Fig. 11(a)). The two Stage-3 stops are tangent configurations,
which §4.3.3 answers (`:522-530`, `:567-571`), not the update: `C0043` is a
cylinder of radius 0.4 inside one of radius 1 with its axis 0.6 away, the
two touching along a generator; `F0059` is two cylinders of radius 0.35
with crossing perpendicular axes, whose intersection curves cross at two
tangent points. With the mint the tangent generator or the crossing point is
a vertex of both operand meshes and Stage 3 types the mesh edges at it;
without it Stage 3 cannot match the edge to a curve.

*2026-12-05 — `P0029` without P3a, read.* Its Stage 4 lacks nothing; the
miss is at §4.2.1. The failing feature cuts a circle of radius 24.128865
through a prism (Subtract, 76 faces against 36). The cut cylinder's bottom
rim dips 1.4550e-2 through the prism's bottom cap plane over an arc 2.37
long, and at the natural density the nearest rim vertex is 0.168 above the
cap, so the two meshes do not meet there — Case III (`:438-448`). T6 visited
exactly those pairs (the cap triangle against three lateral triangles,
coarse distance 0.168 inside a reach of 1.4551) and dropped them at its
capture test: the cap is two triangles whose one-rings hold the side walls,
and the cylinder does cross a wall. The build emitted with no failure
recorded, an uncut square cap with the cylinder's rim passing below it, and
only kernel-v2's self-intersection gate stopped it. With the mint on, the
pierce points are rim samples of both meshes, the chord between them lies in
the cap plane, T4 names it and the loop adopts after two iterations.

The capture test now takes each one-ring in the triangle's own face mesh
(`failures::RingCapture`; N89 item 2), which is how the paper states the
case: "the two triangle meshes of surfaces S_A and S_B" (`:450-451`). With
P3a off under that reading, T6 names the cap and the lateral, the loop
refines twice and `P0029` builds CORRECT, as do its four moved builds. The
mint's other customers are unchanged by it: `F0057` all four motions,
`C0058` motion 0 and `F0084` motion 0 stay loud, `R0009`'s four motions
still differ quietly in exact volume, `P0055` motion 2 still goes from loud
to OK (corpus 360C / 9E / 5EE; sweep 1,377 OK / 109 ERR / 10 DIFF with P3a
off, one binary, switch deleted after the run). P3a stays.

### N83 — §4.5.4 detection reads the EMITTED B-Rep, not the updated mesh, and skips cone, sphere and torus charts (matrix O-4)

**Paper.** §4.5.4 (`:752-758`): detect "new intersections that may arise
during mesh updating" and refine locally.

**Implementation.** The mesh census `boolean/failures.rs:589`
`illegal_intersection_sites` is test-only (its comment: T3 becomes the
trigger when Phase 2 makes the Stage-4 mesh valid). Production detection is
T3b `output_curve_crossings` and T3c `output_loop_crossings` on the emitted
body. T3c skips cone, sphere and torus charts and axis-wrapping cylinder
loops; T3b skips planar faces, straight edges and `SurfacePair` edges (their
docs name the gaps).

**Remediation.** The mesh census becomes the trigger when cleanup Phase 2b
leaves the updated mesh valid (spec `yang_452_refinement_loop.md` §3); the
coverage gaps are named follow-ups. Matrix 4.5.4-02, -03. **State: OPEN**
(found 2026-10-16).

**Amendment (2026-11-22) — T3c reads a loop that folds back over itself.**
`output_loop_crossings` compares non-adjacent segments of a loop, and two
adjacent segments cannot cross, so a loop that walks out along an edge and
back over it passed every output check: the Euler characteristic, the volume
and the crossing reader (N2, P0027 moved rigidly). `output_loop_spurs`
(`boolean/failures.rs`) reads each loop vertex whose two edges carry one
curve and records a T3 site when both leave the vertex on the same side of
it. One curve and one side are decided per curve kind: two straight edges by
the sine of the angle between them (at most 1e-9, the constant the input
backtrack rule already uses; the measured corners are at or below 4e-12 or at
or above 1e-2, see N2); two circle or ellipse arcs by equal fields and the
order of the three vertices in the curve parameter; two `SurfacePair` edges
by the tangent rule of N76, with its decisiveness floor. Every face type is read: the test needs
no chart.

Not decided, each a named gap: a corner on a parabola or hyperbola (below); a
straight walk out and back to the same model point (a crack: the far ends within the model band of each other), which is
how an exact tangential contact is emitted today (C0056 in every orientation,
F0055 in four of four rigid motions) and whose adjudication is not this
entry; a conic corner with an edge of a half turn; a `SurfacePair` corner
with a chord further than 60° off the tangent (P0034, 18 corners, none a
fold). State unchanged: OPEN (the mesh census is still not the trigger, and
the chart gaps of T3b and T3c stand).

**The open conics, and what stops them being read.** The parameter-order
rule decides a parabola or hyperbola corner exactly as it decides an arc.
Wired for them, the rewrite tier stops in 13 tests of six files
(`yang-rs/tests/yr21_adversary.rs`, `yr21_cone_ellipse.rs`,
`yr22_adversary.rs`, `yr22_cone_parabola.rs`, `yr23_adversary.rs`,
`yr23_cone_hyperbola.rs`), all on one fixture shape: a hand-built
`LabelMock` arrangement, a fan from the cone's apex and a fan in the cutting
plane over a ring of points of the section, closed between the ring's last
and first point. For an ellipse the ring is the closed section. For a
parabola or hyperbola it is an arc of an open curve, and the closing edge
— a chord in the cutting plane, bordered by one cone-attributed and one
plane-attributed triangle — is typed as the section curve like every other
edge of the ring. The emitted loop is then 23 short parabola edges and one
long one that covers them all: a loop that bounds nothing, which no cone
and plane can produce, and which those tests have asserted `Ok` since
PR-YR22 because nothing read the emitted loop. The reading is right and the
fixtures are wrong; until they are rebuilt on a real closure (the section
arc run out to the cone's base, closed by the base rim on the cone and the
base chord on the plane) a corner on an open conic is not decided. The
corpus, its rigid motions and seed 6 hold no fold on any conic, so nothing
measured rides on it. Real-geometry coverage of the same sections is
`yr22_cone_parabola.rs::oracle8_e2e_theta_eq_alpha_cone_union_box_on_parabola`
and `kernel-v2/tests/kv5b_curved_boolean.rs`, which pass with the open
conics read.

**Measured (2026-12-23) — the mesh census on the adopted updated mesh.**
The remediation waits for a valid updated mesh; with F2 landed this reads
whether it has one. A print-only census in a scratch binary (tree restored)
ran `cherchi_rs::detect_improper_contacts` on the Stage-5 mesh of every run
— the whole arrangement after the §4.4.1 update, before the op's triangles
are kept — classified every pair by face, operand and carrier surface, and
marked the runs that are adopted. 366 of the 374 corpus cases were
measured. F0064 was left out, and seven (P0005, P0025, P0028, P0029, P0031,
P0043, P0056) ran into a 14 GB address-space cap inside the pair census
itself (P0028 and P0029 peak near 250 MB without it).

- 142 of 1,142 adopted meshes carry improper pairs, in 69 cases: 68
  CORRECT and F0055. As the loop's trigger today, T3 would send those 68
  to refinement.
- 1,530,887 pairs: 1,223,556 between two triangles of ONE face (F0055
  1,110,076; C0043 82,918; C0056 17,586; C0103 10,268), 307,148 between the
  two operands on two different surfaces, 183 between two faces of one
  operand. None lies on a surface the two operands share, and none is
  unresolved.
- Read against the update's own per-patch outcomes (`YANG_441_UPDATE_CENSUS`
  into the same file, 365 cases): no adopted mesh whose every intersected
  patch was planned without a refusal has an improper pair (89 of 89
  clean). In 51 of the 69 cases every dirty mesh has a patch the update did
  not rebuild; they hold 1,522,482 of the pairs, and the commonest reason
  is the d(T) refusal (`ChordDegradation`, N106), then torus charts,
  duplicate-vertex and theta-unwrap refusals. 16 cases (F0024,
  F0077–F0082, F0084, F0085, R0012, R0014, R0031, R0060, R0076, R0081,
  R0098; 3,196 pairs) are dirty in runs for which the update census
  printed nothing, and two (F0083, P0015) are mixed. An unrebuilt patch is
  not sufficient: 288 adopted meshes have one and are clean.
- One pair read, F0024: a vertex of A lies on an unsplit edge of B, one
  ulp off in x. A T-junction along a contact line, not a crossing.
- Cost of the census alone: 9,480 s of CPU over the corpus, and the seven
  cases above.

The precondition does not hold yet. The mesh is clean wherever the update
rebuilt every patch, and N106's refusals are the first thing between this
entry and its trigger. N106 is F5b's: the owner ruled on 2026-11-06 that
the d(T) refusal stays until Stage 1 samples a face's interior, so this
entry cannot close inside F3 (roadmap F3, 2026-12-28). Not read: how deep the pairs are (a touch one ulp
deep, like F0024's, against a chord-deep crossing), why 16 cases print no
update census, and whether refinement clears any of the 68. State
unchanged: OPEN.

### N84 — Failure collection stops at the first fire (matrix O-5)

**Paper.** §4.5 (`:656-659`): "we collect the point pairs" that fail, then
refine the regions they name.

**Implementation.** Only the OffCurve gates record and continue
(`stage4_correct.rs:174-185`). About fifty `LocalRefinementRequired` returns
and the §4-I9 STOP end Stage 4 at the first fire, so one run names one
vertex's faces and the loop learns the rest one iteration at a time.

**Remediation.** Record-and-continue at each return site (a Phase-1
follow-up of `specs/yang_452_refinement_loop.md`).

**Progress 2026-12-10 (F3 L2, the relocation phase).** In
`stage4_relocate_and_correct_inner` the 16 stops that end the relocation of
one vertex (the circle, ellipse, vertex and point-pair junction declines;
the surface-pair loop's endpoint mix and failed implicit-pair relocation;
the torus loop's endpoint mix, more-than-two-partner case and six failed
relocations) now record the vertex in `t1_stops` and go on to the next
(`t1_stop!`). The stage exits where the OffCurve collection already exits,
before any later pass reads the mesh, and `record_collected_spans` records
one T1 site per collected vertex with its C_p span's faces, so the loop's
next density names every failing region at once. The returned error is the
first stop, the one today's code returned; the wrapper keeps it over any
error a later step would have raised. A build with no stop is unchanged.
Measured: corpus **359C / 0W / 10E / 5EE / 0T**, every case's category and
detail identical to the flip's run; rotation sweep 1,385 OK / 102 ERR /
9 DIFF, every SWEEP line identical; the probe (`YANG_452_PROBE`,
`[t1-collect]`) shows 21 collecting exits, 12 of them with 2–4 stops
(P0026 and P0022 moved rigidly), none replacing a later error; rewrite tier
pass; always-on harness 689 / 0.

**Still first-fire** (`stage4_correct.rs`): the curve-typing stops before
any point is relocated (about a dozen in the classification phase), the six
ambiguity audits (a vertex on two curve types), the chord-band `None` stop,
the no-skip audit, the three-tori edge and the Fig. 11(b) merge's round cap;
outside it, the §4-I9 STOP, `PhantomIntersectionLoop` and the other stages'
`LocalRefinementRequired` sites. None of them is a point pair that failed to
converge after optimization (`:656-659`); each fires before optimization or
reads a whole-mesh invariant. They stay F3 debt (roadmap F3 L2b). **State:
OPEN** (found 2026-10-16; relocation phase collects since 2026-12-10).

### N85 — d_ε is scaled per operand by its circle-RIM bounding box, not the model's (matrix U-1)

**Paper.** §4.1 (`:391-395`): "select d_ε as … 10⁻²·d relative to the
diagonal length d of the AABB of the B-Rep model".

**Implementation.** `CHORD_BASE = 1e-2` is the paper's
(`normals_chord_bounds.rs:124`); the scale is not. `curved_chord_bound`
(`normals_chord_bounds.rs:234`) takes the AABB of the operand's CIRCLE RIMS,
min-folded with each cone's own bound; sphere uses 2r√3, torus R + r,
ellipse the major radius; all-planar operands get `None`. A large box with a
small hole is discretized at the hole's scale. D11 (HISTORICAL) describes
the deleted legacy combined-AABB rule; N72 names the operand budget without
recording how it departs from the paper.

**Remediation.** Move the base to the model AABB, measured on the corpus
(a STRICTER-or-looser change per case, so a full run). Matrix 4.1-18,
`s41 F1`. **2026-10-27 (F5 Steps 1 & 3, `specs/yang_41_deps_from_bbox.md`, probe `YANG_S1_DEPS_CENSUS`):**
- *Step 1 census:* across all `2,814` initial operand constructions (`361` boolean-invoking corpus cases; `1,672` all-planar, `1,142` curved-face; corpus `360C / 0W / 9E / 5EE / 0T`), `224 / 1,142` (`19.6 %`) curved operands today carry 2–3 distinct Stage-1 `d_ε` values across their own faces/edges; `d_eps_bbox / d_eps_today_primary` has `645` equal (`|r − 1| ≤ 1e-6`), `395` coarser under model AABB (`max = 15.418×` on `R0035`, `14.241×` on `F0083`), and `102` tighter (`min = 0.1079×` on `P0016`, `0.1731×` on `P0029`; quantiles `p05 = 0.7478`, `p50 = 1.0000`, `p75 = 1.9136`, `p95 = 8.2864`).
- *Step 3 trial (reverted — F2/F3 & Stage-4 lockstep blocker):* switching Stage 1/3/5/6 to `brep_curved_chord_bound` (`10⁻² · d` of `brep_model_aabb`, `None` on all-planar straight-edged solids; off-limits `stage4_correct.rs:680`, `stage4_relocate.rs:1856`, `domain_postcondition.rs:12` untouched) scored **`356C / 0W / 13E / 5EE / 0T` over `374`** (`wall 1115.26 s`), regressing **4 `SUPPORTED_CORRECT` cases to `ERROR`**: `P0046` (`6.19×` coarser 7-cone revolve → `ring rejected by CDT`) and `R0032` (`8.21×` coarser 588-cone gear revolve + `3.82×–5.65×` coarser `SurfacePair` → `patch triangulation folded`), directly confirming roadmap F5's ordering note that `N88` cross-patch cone folds shield coarse patches until **F2** (`update_patch`, `N2`) + **F3** (`N83` §4.5.4 curved-face loop-crossing + §4.5.2 local refinement) land; `P0007` (`13.65×` coarser `SurfacePair` re-entry chain → `RelocationCrossedCarrierVertex`, F2/F3 `N2`/`N62`); and `F0084` (`7.56×` coarser small cylinder on 796-plane body → `LocalRefinementRequired`, F3 `N84`/`N62` + Stage-4 `input_curved_chord_bound` mismatch, which also shifted `F0064`'s error text to `OffCurveBeyondChordBand`). All 6 failing `yang-rs --lib` tests (`1081 passed; 6 failed`) were pre-`N85` formula pins (`n72_cone_band_readback` ×4, `s1_self_contact` ×1, `planar_full_ellipse_cap_reenters_stage1` ×1). Reverted cleanly to Step 2 (`e6932757`); re-land after F2/F3 and Stage-4 restructuring move `stage4_correct.rs:680` / `stage4_relocate.rs:1856` / `domain_postcondition.rs:12` in lockstep. **State: OPEN** (found 2026-10-16).
- *2026-12-30, the switch (record in `specs/yang_41_deps_from_bbox.md` §6):* with F2 landed and the §4.5.2 loop running to density ×64, Stage 4 moves in lockstep with Stage 1. One operand-level `d_ε = 10⁻² · d` (`brep_curved_chord_bound`, carried on the B-Rep as `BRep::stage1_chord_bound`; `None` on an all-planar straight-edged model) replaces every per-kind bound in Stage 1 (circle / ellipse / hyperbola / surface-pair chains, cylinder chart, sphere grid, torus patch, self-contact halving) and every readback (`owner_stage1_chord_budget`, Stage 3 `chord_tol_for_curved_owner` / `cone_chord_tol_for_owner` / the sphere arm / `torus_chord_tol_for_owner`, Stage 4 `input_curved_chord_bound` / `stage4_chord_band` / `cone_chord_budget_from_owner` / `face_chord_bound` / `face_error_budget`, Stage 6 `tol_for` and the coincident-cylinder sheet match). The cone min-fold (N88) and the per-band cone bound (N38) are no longer read. Left on the pair's own local scale: `stage5_output_refine::pair_chord_certified` (a branch certificate of a curve; the edge it types is discretized by the NEXT model's bound, which no operand of this boolean carries); the surface-pair pre-pass still asks `surface_pair_chain_bound` whether the pair is valid and takes its bound from the model.
  - *Measured (release, 8 jobs, 900 s budget):* **`359C / 0W / 10E / 5EE / 0T` over `374`** (wall `1147.9 s`) against the base's `360C / 0W / 9E / 5EE / 0T` (wall `1113.7 s`, every category equal to the committed `results.json`). The nine base ERROR rows keep their text. The October trial's four losses hold CORRECT: `F0084` (body `d_ε` `5.025e-3 → 3.258e-2 … 4.077e-2`, 6.5–8.1× coarser), `P0007` (pair chains `1.780e-6 → 2.429e-5`, 13.6×), `P0046` (`0.1392 → 0.8611`, 6.2×; re-entering `0.2927 → 0.6085 / 0.7041`), `R0032` (gear `1.025 → 8.415`, 8.2×; re-entering torus+cone `0.1520 … 4.428 → 0.580 / 0.858 / 1.652`). Of `1,143` curved operands the bound is unchanged on `645`, coarser on `395`, tighter on `103` (ratio `0.108 … 15.4`). `52` CORRECT cases report different oracle figures; none changes its solid count or exact volume, the worst on-surface residual is `4.8e-10` relative (`R0015`, `2.8e-10` before).
  - *The one mover, `F0064` (`SUPPORTED_CORRECT → ERROR`, re-run alone: `637.9 s` CORRECT → `305.7 s` ERROR):* `Extrude 4`'s auto-union ends `§4.5.2 local refinement ended with 3 unresolved failure site(s): MissedIntersection×3; first MissedIntersection on faces [(A, 595), (B, 6)]: tris 2486×81 touch within 2.675e-7 at (1.496243e-1, -7.878742e-2, 7.338595e-1)`. Operand A (611 planes + 1 cylinder, 12 circle arcs) has `d_ε` `5.428e-3 → 1.390e-2` (2.56× coarser). The natural run fails on 3 sites where the base fails on 252 (Stage 4's band is the coarser bound: no reversal, domain fire or refused patch is left), and the loop then climbs ×2 … ×64 with one or two `MissedIntersection` sites on A's face 595 at every rung in BOTH builds — touch distance at ×16 / ×32 / ×64: base `1.8e-5 / 3.8e-6 / none` (adopted), trial `2.1e-5 / 8.8e-6 / 3.3e-6` (`RefinementExhausted`, N66). F0064 is the loop's ceiling customer (CORRECT only since the ceiling went 16 → 64 on 2026-12-22, N67); a 2.56× coarser base bound puts the ×64 mesh about two thirds of a rung behind where it was. Reading (inferred from the trend, not run): the case names the loop's ceiling `FACE_REFINE_MAX = 64` (N67, unsigned) — a site the paper's loop would go on refining locally (F3 L3, N62). **`F0064` is a named dip against F3** (roadmap §1 item 4): removing the per-kind scales is what costs it, and no band is widened to keep it.
  - *Timing:* the corpus run a second time on the commit's binary gives the same score and identical result lines (wall `1072.7 s`). Per-case times summed: base `8,525.8 s`, trial `8,534.7 s` and `7,938.0 s` — inside the machine's load noise. Re-run alone, the one case past 2× that stays there is `R0032` (`33.3 s → 65.3 s`); `R0003` `90.8 s → 144.2 s`, `P0039` `13.4 s → 22.5 s`, `P0009` `11.0 s → 14.9 s`.
  - *Moved rigidly:* rotation sweep (1,865 lines against the tree before the switch): 1,384 builds equal their reference for 1,389. `F0064`'s three matching motions still build the one body they built (they read DIFF against a reference that now stops), and its fourth, which stopped on the Stage-0 coplanar wall, builds; `R0059` motion 0 builds where it stopped. Three builds are lost, each loudly: `F0067` motion 1 (the typed `coplanar input face pair` wall, N25 / F6), `P0045` motion 3 (`NonManifoldMesh` on an operand's own chart face, then `reassembled output would be non-2-manifold` — Stage 1's chart mesh, F5b item 3) and `R0059` motion 3 (kernel-v2 `VertexOffSurface`). `R0059` motion 1 and `R0085` motion 2 keep stopping, now on that same `VertexOffSurface`: the Stage-1 check that refused their surface-pair chain override (`neither on the curve … nor on a sub-chord within the chain bound`) admits it under the wider bound, and the point reaches the output off its surface, where kernel-v2's validation refuses the body (read from the two error texts, not instrumented; a reverted Stage-0 mint is N82 / N86, F6).
  - *Prospector:* Seed 6 (200 candidates, 600 s budget, against the tree before the switch): 185 correct / 12 errors / 3 timeouts for 189 / 9 / 2, no WRONG, total CPU 5,991 s for 5,318 s. Four candidates move, each loudly. `X00000006-00130`: a torus face's own Stage-1 mesh crosses itself at `d_ε` 17.8 on a model 1,784 across (rim count 8); the self-contact guard halves that face's bound four times and the mesh does not change, because the face is rim-sampled and has no bound of its own to take — Stage 1's face mesh, F5b item 3. `X00000006-00102`: `RelocationCrossedCarrierVertex` on the natural run of a union, with no rung of the §4.5.2 loop after it (read from the stage timer) — F3, the first-fire stops of L2b. `X00000006-00007`: every boolean of the build ends without a failure and kernel-v2's render tessellation refuses a cone patch of one result (`patch triangulation folded`, half-angle tangent 2.70) — kernel-v2's developable tessellator, kernel 1.0 gate 3. `X00000006-00097`: over the 600 s budget where it took 553 s; replayed alone without a budget it builds in 529 s with no error and every mesh oracle passing — cost, not a stop.
  - *Tests:* `yang-rs --lib` 1,188 passed / 0 failed / 2 ignored; rewrite tier green; the always-on harness job 754 passed / 1 failed over 107 binaries, the one being `assay_metamorphic` `P0016`, which compared the TEXT of two `exact volume unavailable` errors — both builds lack a closed form on the same face, one meeting an ellipse arc first and the other a hyperbola arc, which is emission order; it compares the kind now and passes (33 / 0). Nine formula pins moved to the paper's bound (seven in the lib, `yr16_adversary`'s min-fold pin and `kv6c_frustum_cone`'s sagitta threshold). kernel-v2 `s4_line_pp_corner_chain` measured the drilled scoop as the difference of two default-tolerance render meshes inside a 50 % band, which held only while the boolean kept the operand's samples; it now renders both solids at chord tolerance `1e-6` and holds the removed volume to the analytic scoop within `1e-3` (`0.0157273` for `0.0157305`). The per-band cone bound (N38) and the cone min-fold are no longer read by any production path: **N38 RESOLVED with this entry**. `cone_band_chord_bound`, `curved_chord_bound`, `sphere_chord_bound`, `torus_chord_bound` and the ellipse bounds remain for `YANG_S1_DEPS_CENSUS` and as the tests' mutation guards. Left on a pair's own scale: `stage5_output_refine::pair_chord_certified` (it certifies a branch of a curve; the edge it types is discretized by the bound of the next model it belongs to). **State: RESOLVED.**

### N86 — Stage 0 carries its own Fig-11 mesh-updating subsystem (matrix U-2)

**Paper.** §4.5.5 (`:717-731`) produces identical meshes on the shared
trimmed surface; mesh updating is §4.4.1 (`:546-571`), once.

**Implementation.** `stage0/reloc.rs` holds about 2.4k production lines
(lines 1–2394 before its test modules): star-cavity carving and ear-clip
repair, minted-vertex and region relocation, Lawson flips, the Fig-11(a)
split and slide and the Fig-11(b) backtrack merge
(`relocate_minted_vertex`, `relocate_minted_region`, `fig11_split_cavity`,
`fig11_slide_splice`), driven from `stage0/mod.rs`. It is a second §4.3 +
§4.4.1 applied to overlay mints before Stage 1. No entry recorded it,
cleanup §5 declares Stage 0 "not touched", and the debt count did not see
it.

**Remediation.** Cleanup §2 gains a Stage-0 row; the subsystem retires into
the one §4.4.1 update once the overlay mints are relocated there. **State:
OPEN** (found 2026-10-16).

**Who needs it (measured 2026-12-05, corpus at `48734fd4`, nothing
removed).** `YANG_REPAIR_CENSUS` counts every arm of the ladder that acts
(lines `s0_*`). 81 of the 374 cases reach an overlay pair (439 pairs) and
38 of them move overlay vertices onto a rim curve (67,800 vertices; `F0088`,
`F0090`, `F0067` and `F0089` hold 55,619 of them). The ladder acts in 24
cases — 22 CORRECT, `F0064` (ERROR, the open tail row) and `R0088`
(EXPECTED_ERROR):

| arm | times | cases |
|---|---|---|
| edge flip | 272 | 20 |
| one vertex's star re-fanned | 98 | 14 |
| a region of several re-triangulated | 176 | 16 |
| Fig. 11(b) merge | 68 | 6 (`F0064`, `F0067`, `R0026`, `R0051`, `R0059`, `R0099`) |
| Fig. 11(a) split | 1 | 1 (`R0099`) |
| Fig. 11(a) slide | 6 | 2 (`F0064`, `F0072`) |
| revert to the chord position (N115) | 199 | 10 |
| rim-order settle | 16 | 4 (`F0067`, `R0051`, `R0059`, `R0099`) |

Two groups. In 14 cases the ladder only re-triangulates — flips and
re-fans, the triangles a moved vertex folded drawn again over the same
regions (`C0048`, `F0068`, `F0069`, `F0086`, `F0087`, `F0089`, `F0090`,
`R0013`, `R0022`, `R0024`, `R0025`, `R0055`, `R0085`, `R0088`). In 10 it
also merges, splits, slides, reverts or re-orders (`F0064`, `F0067`,
`F0072`, `F0088`, `R0026`, `R0051`, `R0059`, `R0063`, `R0072`, `R0099`):
there the arc and the chord it replaced meet the other operand's edges
differently, so the regions themselves change. Both groups exist only
because the 2D Boolean runs on chord rings that Stage 1 has already
discretized and the points are moved onto the curves afterwards (N25,
matrix 4.5.5-03, "before mesh discretizations", `:723-725`). A reading,
not yet a measurement: the first group ends when the overlay's regions are
triangulated after their points are placed, and the second when the 2D
Boolean reads the curves themselves, which is F6's.

**The first group is rebuilt by the §4.4.1 update (2026-12-05).**
`stage0/region_update.rs` (`update_folded_regions`) runs at the head of
every pass of the ladder. A region of one class that holds a folded
triangle with a placed vertex is a trimmed patch: its class-boundary and
domain-boundary edges are its cycles, and `rebuild_patch_domain` — the
function Stage 4's update calls — triangulates it again on the pair's
plane, "through CDT" (`:552-556`). Vertices the overlay merged onto one
position keep their indices; a run of them along the boundary is one point
of the polygon (Fig. 11(b) to (c)), and the triangles of no area between
them are written back so every index stays on the boundary it was on. Every
new triangle passes the overlay's own validity gate (`gate_tri_valid_ex`,
exact positions). A region the update refuses keeps its triangles and the
ladder takes its folds as before.

Measured from one binary, the update off and on, corpus at `8ebc7525`:

| arm | off | on |
|---|---|---|
| region rebuilt by the update | — | 134 in 20 cases |
| edge flip | 272 in 20 cases | 79 in 9 |
| one vertex's star re-fanned | 98 in 14 | 14 in 2 |
| a region of several re-triangulated | 176 in 16 | 23 in 7 |
| Fig. 11(b) merge | 68 in 6 | 68 in 6 |
| Fig. 11(a) split | 1 | 1 |
| Fig. 11(a) slide | 6 in 2 | 8 in 2 (`F0072` 4 → 6) |
| revert to the chord position (N115) | 199 in 10 | 195 in 10 (`F0072` 40 → 36) |
| rim-order settle | 16 in 4 | 16 in 4 |

In all 14 cases of the first group the ladder no longer acts. Of the
second group `F0088` keeps one flip and its two reverts, `R0063` only its
reverts, and the other eight still flip, re-fan or re-triangulate
(`F0064`, `F0067`, `F0072`, `R0026`, `R0051`, `R0059`, `R0072`, `R0099`).
The update refuses 140 regions, all in the second group: 106 at the CDT
(10 cases), 17 where it would remove an interior vertex of the region
(`F0064`, `F0067` — the overlay's tables are indexed by vertex and by
triangle, so the region is kept), and 17 where a new triangle stands on
three exactly collinear sweep vertices (`F0067`, `R0099`). The CDT refusals
were read on five cases before merged vertices were taken as one point:
with no merged vertex on the boundary every one was the boundary crossing
itself (`TriangulationFailed`), which is the second group's definition.
Corpus 360C / 0W / 9E / 5EE / 0T with no category move (four detail
strings, `F0072`, `F0087`, `F0088`, `F0090`); rotation sweep 1,386 OK /
104 ERR / 6 DIFF with no status move (41 lines differ in hash, one also in
a mesh volume digit, one in an edge index of its error text).

Nothing is deleted. The flip, re-fan and region arms still act in the
second group, and the merge and split arms take their candidates from the
re-fan's refusal (`RelocOutcome::NonSimple`), so `stage0/reloc.rs` goes as
a whole with F6's 2D Boolean on the curves. The n-ary path
(`stage0/nary.rs`) has its own flip and revert, not converted. Census lines
`s0_nary_fold_flip` and `s0_nary_fold_revert` now count them: neither fired
in the corpus run, and over the rotation sweep's 1,870 builds they act in
three moved ones — 2 flips and 2 reverts on `R0046` motion 3 (a loud ERROR
either way), 2 reverts on `R0015` motion 1 and 21 on `R0063` motion 3 (both
OK). How many groups reach the n-ary overlay was not counted. With one
build that flips, the n-ary gate is left as it is; its reverts are N115's
and go with F6.

Over the same sweep the pair ladder's census (builds, not cases): 508
regions rebuilt by the update in 101 builds and 380 refused (295 at the
CDT in 50, 72 collinear in 28, 13 interior vertex in 2); the ladder still
flips 187 times in 35 builds, re-fans 32 in 11, re-triangulates 53 regions
in 23, merges 218 in 44, splits 2, slides 48 in 8, reverts 399 in 44 and
settles 25 in 14. No sweep was censused with the update off, so these have
no before figure.

**Why later operations place fewer rim vertices with the update on (read on
`F0087`, 2026-12-05).** Over the corpus the overlays of `F0087`, `F0088`,
`F0089` and `F0090` place 66,122 vertices where they placed 67,800; every
oracle holds and exact volume, body count and Euler characteristic are the
same. On `F0087` the sixth overlay places 180 for 182, straight after the
fifth cut's region is rebuilt where it was flipped. The fifth boolean's
output is the same set of edges either way: the new hole's two rims are
four arcs each, cut at the quadrant points. What differs is the edge the
cap face's hole loop is written from (at 270° with the update, at 180°
without) — the loop walk starts where the cap's triangles put it. The
result then goes through kernel-v2's curve recovery
(`kernel-v2/src/recover.rs`, `recover_output_curves`, N77), which makes
the hole wall one seamed band and takes the seam's foot from the rims'
vertices: the pair closest in azimuth, and among equals the lowest vertex
index. The sixth boolean receives the hole with its seam at 270° in one
run and at 180° in the other, Stage 1 samples that circle from the seam, so
its 14 rim points sit half a step apart and the overlay with the next
cutter meets a different polygon. So the seam of a hole a boolean leaves
untouched follows the order the result was written in, not the geometry:
an index rule outside yang-rs, at the restoration of the boundary curves
(§4.4.2, `:586-598`), F6's. Not read: which clause of the recovery's
choice decided here (the azimuth comparison or the index tie), and the
other three cases.
Pins (`stage0/region_update.rs`): `a_folded_region_is_rebuilt_from_its_boundary`,
`merged_vertices_are_one_point_of_the_polygon`,
`a_boundary_that_crosses_itself_is_refused_and_kept`,
`a_rebuild_that_drops_an_interior_vertex_is_refused_and_kept`,
`a_region_with_no_fold_is_left_alone`.

### N87 — The crease and corner transits apply §4.5.1 to the boundary and corner points the paper sends to §4.5.2 (matrix U-3)

**Paper.** §4.5.1 (`:635-657`, Fig. 13): strategy 1 (optimize across the
boundary) is for points bounded by two successfully optimized points on the
same surface; at a corner s "where more than two surfaces meet" (`:639-640`)
gliding points "may lead to topology errors", so "for other cases, we apply
the second strategy" (`:653-657`) — §4.5.2 refinement.

**Implementation.** `solve_crease_transit` (`stage4_boundary_curve.rs:1560`,
from the Stage-4 triple block `stage4_correct.rs:10498`) truncates at C_b and
re-solves the triple on the neighbour; `corner_transit_apply`
(`stage4_correct.rs:4868`, `stage4_transit.rs` `classify` / `walk_corridor`)
transits ACROSS the model corner — "Yang Fig-13(c)'s declined case, made
deterministic" (`stage4_transit.rs:20-23`). Both run before any bound test,
so §4.5.1's selector is bypassed (matrix 4.5.1-13), and the transit's
emission refinement (`transit_emission_refine`, `stage4_boundary_curve.rs:4788`)
uses a lift-flip criterion, not §4.3.4's (4.5.1-08). The catch-up row for
P0040 graded the transit "faithful — §4.5.1"; that grade is withdrawn by
this entry (row amended). Cleanup §5 lists the corner transit as untouched.

**Remediation.** These absorb cases the paper's §4.5.2 handles; retire them
into the loop once its locality (N62, matrix M-1) lands, one per corpus run.
Matrix 4.5.1-05, -08, -10, -13, `s451 F1`. **State: RESOLVED 2026-11-13**
(found 2026-10-16; amendment below).

**Amendment (2026-11-13): both transits are deleted.** `solve_crease_transit`
with its emission chain (`transit_site_anatomy` through
`transit_emission_write`), `corner_transit_apply`, and the planner modules
`stage4_transit.rs` and `stage4_corridor.rs` are gone, with the debug-only
census blocks of `relocation_domain_postcondition` that read them: about
15,000 lines with their tests. What stays is the paper's half. The triple
block still certifies each relocation against its face's creases
(`crease_crossed_by_step`), the stage-end postconditions still record a
junction that left its face (`corner_crossing_fires`,
`boundary_crease_crossed`), and `boolean::refine_loop` refines until the
failure set is empty (§4.5.1 `:653-657`: "for other cases, we apply the
second strategy"). The removal did not wait for the loop's locality (N62),
which the Remediation line above asked for: the loop refines whole faces
plus a ring today and already answers every case the transits touched.

Evidence, transits switched off against on (`exp/paper-skeleton`,
`YANG_SKELETON=transit`): the corpus is bit-identical on all 374 cases,
including the ten where a transit acts (F0082, P0040, P0050, P0053, R0003,
R0011, R0019, R0044, R0074, R0095); prospector seed 6 is verdict-identical
on 200 candidates; and every one of the 360 CORRECT corpus cases moved by
four rigid motions gives the same verdict with and without the transits,
1,440 runs each way (the check ledger N64's amendment of the same day made a
precondition of a removal). The deletion itself: yang-rs and kernel-v2
suites green, and the corpus hash file equal to the one taken before it.
No named dip.

### N88 — Stage-1 folds across patches break "discretize each patch independently" (matrix U-4)

**Paper.** §4.1 (`:397-402`): "discretize each surface patch independently
without considering its neighbors"; §4.1.2 triangulates the u-v domain first
(`:404-405`).

**Implementation.** Two Stage-1 mechanisms read other patches: the
chart-crossing re-run (`CHART_REFINE_ROUNDS`,
`stage1_tessellate/chart_crossing.rs` `chart_polygon_crossings`) and the
P0008 planar-neighbour chord split
(`stage1_tessellate/planar_neighbor_chords.rs` `split_planar_neighbor_chords`).
Two more, the intra-solid cylinder-pair fold and the thin-band rim fold,
were deleted on 2026-11-13 (amendment below).

**Remediation.** N5 family — cleanup Phase 3 (the §4.1 d_ε certificate and
§4.1.2 domain triangulation). Matrix 4.1-19, `s41 F3`. **State: OPEN**
(found 2026-10-16).

**Amendment (2026-11-13): the two a-priori folds are deleted.**
`cyl_pair_phantom_n` and `face_rim_pair_phantom_n` raised the solid's shared
rim count before the first pass, from the gap between two of its own
cylinders and between two rims of one face. The chart-crossing re-run
already answers both configurations by §4.5.4's own method, detect and
refine: a hole 0.0115 from a plate wall under a rim chord is detected in the
cap's chart and the solid re-run at N = 25 (from 14); a thin cone band's
interleaving rims are detected and the first round demands the count the
fold used to pre-compute
(`tests_unit/m5_case_iv.rs::a_hole_under_a_rim_chord_is_refined_by_the_chart_crossing_retry`,
`tests_unit/s1_chart_crossing.rs::a_spike_under_a_rim_chord_is_reported_with_a_demand_by_one_pass`).
Corpus 360C / 0W / 9E / 5EE / 0T, no case moved; thirteen outputs change and
stay CORRECT (F0087, F0088, F0090, P0014, R0003, R0019, R0032, R0038, R0044,
R0047, R0053, R0054, R0081). Prospector seed 6 is verdict-identical with and
without them. No named dip. What remains of this entry is the re-run's
shared-N refinement (it re-samples every rim of the solid, not the face that
crossed) and the P0008 chord split. State unchanged: OPEN.

### N89 — Smaller unledgered divergences (matrix U-5)

Each is OPEN, each small; recorded together so none is invisible.

1. **`collapse_subtauwork_mesh_edges`** (`stage4_correct/collapse.rs:1007`,
   the #194 collapse; called `stage4_correct.rs:5257` before the
   watertightness gate and `stage5_topology.rs:981` after KV15b) merges ANY
   mesh edge shorter than `TAU_WORK·(1 + scale)` — closest paper statement
   §4.4.1(b) merge (`:560-566`). (matrix §4.3 "code with no paper row",
   `s43 F6`.)

   **Censused 2026-11-25 (`4a8ec737`; roadmap F2 "retire the repairs it
   subsumes"): it is not the §4.4.1 update's to retire whole.** Read with
   `YANG_REPAIR_CENSUS`, with the pass switched off in the same binary, and
   with each collapsed edge read against the arrangement, the patch chains
   and the Stage-4 checkpoints. It acts in no corpus build and in 10 of the
   1,496 rotated ones (C0043 ×3, F0055, F0059 ×4, P0041, R0015). Every edge
   it takes is 3e-20 to 2e-13 long, a few ulp at its scale. Its edges are
   four populations:
   - **Two intersection points** (F0059, F0055, P0041): two arrangement
     points of one loop or one junction whose `f64` images are ulps apart, or
     one operand's rim vertex beside the other's lying on it. In the mesh at
     Stage-4 entry (F0059, read at each checkpoint); the N55 merge does not
     take them. Without the pass F0059 fails under two motions that pass (a
     face loop holding two vertices 1e-16 apart, refused by the render
     tessellator). The paper's §4.3 removal (`:535-536`) and Fig. 11(b)
     merge (`:562-563`).
   - **Two rim points the boundary-curve relocation brings together**
     (R0015, one motion): the relocation runs after the update, and without
     the pass the body leaves with an edge 3.1e-20 long and a passing
     verdict. §4.3's removal again, at a relocation that is out of order
     (N81).
   - **A rim vertex and a vertex inside a face** (C0043): A's rim vertex and
     a vertex of B's cap rim that the Stage-0 overlay left inside A's cap,
     in a union whose kept mesh has no intersection curve. No output edge
     holds the pair; the body is the same without the pass (one motion's
     mesh hash differs).
   - **Two points of ONE operand's mesh**
     (`yang-rs/tests/stage6_arc_orientation.rs::pocket_operand_reenters_plain_boolean`,
     the class #194 was built for). The operand is the output of an earlier
     boolean; its lateral and its caps sample their shared rim an ulp apart,
     and the arrangement mints lateral × cap points of that one operand
     beside them (read at the Stage-2 boundary: every twin lies on faces of
     A alone). Without the pass the build stops as `NonManifoldMesh` at
     every density. The paper has no merge for this: M_A is watertight
     between its patches because Stage 1 "re-sample[s] the boundary curves,
     and reconstruct[s] the triangulation around the boundaries" (§4.1.2
     `:395-402`), and the update never merges two original vertices of one
     mesh. This is a
     Stage-1 defect and the pass is its stand-in.

   **Tried and not landed (2026-11-25).** A merge with the paper's domain —
   a vertex joined by an edge to an intersection point (a vertex of both
   operands' meshes) and within the band of it merges with it, before the
   update and again after the boundary-curve relocation — in place of the
   pass. Corpus 360C / 0W / 9E / 5EE / 0T with `results.json`
   byte-identical; 1,864 of 1,870 sweep lines identical (C0043 one hash;
   F0059 one hash and two already-failing motions failing with another
   message; P0041 two hashes, one natural run adopted where the loop had
   refined); seed 6 189C / 0W / 9E / 2T, nothing moved; always-on harness
   105 binaries, none failing. The rewrite tier then stopped on the
   fourth population above, which the paper's domain excludes by
   construction. The change was backed out; nothing in the kernel moved.

   Remediation: the operand-self twins go with F5b (one CDT per face on
   shared boundary samples; the pass retires when no operand mesh holds
   them). The other populations go with F2's Fig. 11(b) item (N55, item 7
   below) and the split of Stage 4 along the paper's sub-steps (N81).

   **Re-censused 2026-11-26, with the same-point classes merged before the
   update (N55 amendment, spec §8.6).** The first population has left the
   pass: its Stage-4 site takes nothing on the corpus or over the sweep's
   1,870 builds, and no class reaches the update (38 did). Over the sweep
   the pass took 46 pairs in 10 builds; it takes 5 in 3, all at its Stage-5
   site — the boundary-relocation pair (R0015 m1) and the rim-beside-interior
   pairs (C0043 m1, m2). The pass is unchanged: the fourth population is
   pinned by `pocket_operand_reenters_plain_boolean` and belongs to F5b, and
   R0015's pair to the Stage-4 sub-step split (N81).
2. **The T6 detection floor** `2·max(TAU_MODEL, scale·TAU_WORK)`
   (`shell_contact.rs:316`, `:463-476`): a site needs both leaves to cross
   the other's exact surface by more than the band, so tangencies and
   sub-band loops are never sites (§4.2 `:499-501` seeds both; see N91). The
   Fig. 7 caption's "d_ε = 0.05d" AABB expansion (`:425-431`) is replaced by
   per-triangle exact deviation (low weight). Matrix 4.2-05, 4.2-10.
   *The capture test* (`boolean/failures.rs` `RingCapture`) is the local
   reading of "the two meshes do not intersect" (`:525-530`): a pair is the
   arrangement's own when it joined some pair of the two triangles'
   one-rings. Since 2026-12-05 each one-ring is taken in the triangle's own
   face mesh, because the case is stated for the meshes of two surfaces
   (`:450-451`); a ring that crossed onto a neighbouring face credited a cap
   × lateral near-miss to the side wall's crossing (`P0029` without P3a,
   N82). The one-ring itself — instead of the whole face pair — is the
   2026-10-14 reading and stays unsigned. On the corpus the per-face ring
   adds one site on `P0027` and five face pairs each on `R0019` and `R0032`,
   all adopted by the loop; no category moves. The §4.3.3 small-loop
   detector reads the same capture. Pin:
   `s452_missed_intersection.rs::a_join_on_a_neighbouring_face_does_not_capture_the_pair`.
3. **~~Parabola and Hyperbola curves are never reversal-tested.~~ RESOLVED (2026-10-24; REOPENED 2026-10-27; RE-RESOLVED 2026-10-27).**
   *2026-10-24:* `conic_param`, `conics_equal_up_to_normal_sign`,
   `mixed_cycle_shared_conic`, and `conic_param_deltas` covered `Parabola`
   (`crate::geom::parabola_param`) and `Hyperbola` (`crate::geom::hyperbola_param`),
   deleting `YANG_441_OPEN_CONIC_PARAM` and bounding `Parabola` crease edges in
   `CreaseArc::contains` (`stage4_boundary_curve.rs`) and `inside_span`
   (`boolean/failures.rs`).
   *2026-10-27 reopen + fix:* the literature check caught that
   `sweep_reversed_intersections` (`stage4_correct/reversal.rs`) still filtered
   cycle admission by a curve-variant list omitting `Parabola`/`Hyperbola` and
   pre-filtered `angle_site_tangent` to `Circle | Ellipse` (leaving the open-conic
   tangent arms dead). Cycle admission (`reversal.rs:107-116`,
   `any_cross_incidence`) now admits every cycle containing a cross-operand
   (`A × B`) edge by Phase-A incidence alone without enumerating curve types,
   `all_conic` (`:126-131`) checks `geom::curve_plane(c).is_some()`, a
   zero-corner cycle on a single non-periodic conic (`!conic_param_periodic`,
   `:174-217`, cf. `stage4_splice::order_along_curve`) bounds its open arc by
   `[t_min, t_max]` while sweeping interior arc vertices, and
   `angle_site_tangent` (`:1566-1684`) activates the live `Parabola` (`:1570`)
   and `Hyperbola` (`:1646`) tangent arms. Pinned through
   `sweep_reversed_intersections` by
   `tests_unit/i13_junction_overrun.rs::n89_item3_sweep_visits_and_corrects_all_hyperbola_prism_cone_loop`
   (4-hyperbola prism × cone lateral loop),
   `::n89_item3_sweep_visits_and_corrects_all_parabola_lens_loop` (2-parabola
   oblique-plane × cone lens loop), and helper pin
   `::conic_param_and_reversal_cover_parabola_and_hyperbola`. Matrix `4.5.3-08`
   and `4.5.3-04` remain `PARTIAL` (`LineSegment` `incidence.len() != 2` skip and
   analytic-conic derivative / mixed-cycle `ParamOrder` substitution).
4. **~~Ellipse-edged planar faces are a Stage-0 `face-unsupported` wall~~ RESOLVED (2026-10-27, roadmap F6).**
   `mixed_planar_face` and `mixed_face_polygon_2d` (`stage0/frame.rs:1017`,
   `:1061`) now admit planar faces whose outer and hole loops are closed
   1-edge `Circle | Ellipse` rings or multi-edge loops mixing `LineSegment`
   and open `Circle | Ellipse | SurfacePair` arcs (§4.5.5 `:718-732`, Fig. 16
   `:752-760`). `RimCurve::Ellipse` (`stage0/rim_chords.rs:29`, `:240`
   `mixed_chord_ctxs`, `:359` `resolve_rim_chord_vertex`, `:1480`
   `collect_mixed_crossings`, `:1866` `settle_rim_chain_order`) resolves
   partner-edge crossings via the exact `RBig` rational quadratic in the
   normalized ellipse chart `(u, v) = (((p − c)·m)/a, ((p − c)·w)/b)` and
   sweep x-events by closed-form affine-radial projection onto the exact
   ellipse, propagating shared split points into incident lateral faces via
   `rim_overrides` (`stage1_tessellate.rs:1201`; N27 scope widened to
   `Curve::Ellipse`, DELEGATED, re-adjudicated at F5) while preserving exact
   analytic `Curve::Ellipse` / `Curve::EllipseArc` boundaries and leaving
   `stage0/reloc.rs` untouched. Pinned by
   `crates/kernel-v2/tests/f6_ellipse_coplanar.rs`
   (`smallest_ellipse_cap_coplanar_repro_via_adapter`,
   `coplanar_ellipse_caps_preserve_exact_ellipse_arcs_in_arena`,
   `fig24b_4_rotated_elliptical_cap_cylinders_sequential_union`,
   `fig24b_24_rotated_elliptical_cap_cylinders_sequential_union` — the 24
   coplanar-capped elliptical-cylinder sequential union of §5.5 Fig. 24(b),
   `:962-966`) and
   `tests_unit/s0_pair_chain_mixed_admission.rs::ellipse_chord_crossing_and_x_event_mint_on_the_exact_ellipse`.
   Corpus held at 360C / 0W / 9E / 5EE / 0T over 374 (zero moves). Matrix
   4.5.5-05 amended (remains PARTIAL on remaining non-ellipse refusals),
   5.5-03 → FAITHFUL.
5. ~~**The coincident-cylinder Stage 0** (`stage0/cylinder.rs:416`
   `coincident_cylinder_stage0`) extends §4.5.5 to coincident cylinders
   with no entry (N25 covers plane groups only).~~ **LEDGERED as N103
   (PROPOSED, 2026-10-27, roadmap F6):** audited step-by-step against §4.5.5
   (`:718-732`) and planar Stage 0 in `specs/yang_455_cosurface_cylinder.md`,
   customer-censused across crate tests and the 374-case release corpus via
   `YANG_CYL_STAGE0_CENSUS=<file>`, and given dedicated entry **N103** below
   (awaits prose user sign-off under A15.7).
6. **The §4.5.3 overtake arms** (the R0059 straight-run arm and P0036's
   carried-curve sibling) are recorded only as N29 amendments; they bypass
   the curve-endpoint guard and the paper-order removal of Phase 2a.
7. **The Fig. 11(b) merge threshold.** N55 records identity-only merging but
   not that the paper's merge is a QUALITY threshold ("too close", `:560-566`).
   **Threshold RULED by the owner, 2026-11-25 (prose sign-off, A15.7):**
   Fig. 11(b)'s "too close" (`refs/text/yang2025_hybrid_boolean.txt:562-563`)
   is read as *the same point within floating-point roundoff*,
   `TAU_WORK·(1 + scale)` (`is_relocation_coincidence`). The paper gives no
   number; this is our recorded choice where it is silent. Basis: every pair
   the merges take is 3e-20…2e-13 apart (N89 item 1 census, N55 amendment
   2026-11-25), so no measured customer needs more; d_ε is a per-surface
   chord bound (7e-4…1e2 across pinned cases) that changes under rotation
   (N5), so it is no merge distance; a wider merge moves operand rim vertices
   and must agree across the two faces of a boundary edge. A quality
   threshold (a ratio of the split edge's length, guarded by the d(T)
   recompute of `:569-571`) is a separate increment, taken only with a
   census of |pq| against the split edge that names a customer. The
   threshold is settled; the MECHANISM is not: the merge is still an ordered
   index rewrite ahead of the CDT (N55 amendment 2026-11-25), which the
   update's CDT input replaces (`specs/yang_f2_fig11b_cdt_input_merge.md`).
   *Census 2026-11-25 (spec §6, print-only primitive
   `stage4_fig11b::fig11b_vertex_classes`):* every N55 merge (294 corpus,
   884 sweep) lies in a class of the update-input domain, exact duplicates
   included; no class is wider than the band; the classes add five merges
   no pass makes today (F0060 ×2, P0041 #2, R0032 #0/#1 at 1.8e-12 and
   2.2e-12, the widest pairs the band admits anywhere measured).
   *Census by paper statement 2026-11-26 (spec §8):* the classes hold
   three statements, not one — §4.3.3's removal (five of six of the N55
   scan's merges), Fig. 11(b) (33 of 294 on the corpus, 147 of 884 over the
   sweep) and the near-curve removal of `:563-564`. The ruling above was
   given for Fig. 11(b)'s "too close"; every pair of the other two kinds is
   inside the same roundoff band, so the wiring needs no further threshold
   (N55 amendment 2026-11-26). *Wired 2026-11-26 as an order-free merge at
   the scan's site (spec §8.6, N55 amendment):* the line pinch is ruled, the
   scan is deleted, and the classes add the predicted merges (F0060 ×2,
   P0041, R0032 m0/m1) with the corpus held. The CDT-input form is the open
   remainder.
8. **The Stage-2 broad phase** is a median-split BVH (`shell_contact.rs`
   `struct Bvh`), not the paper's octree (`:434`) — performance-only, same
   candidate set; D12 (HISTORICAL) cites deleted code, and cherchi-rs's own
   pair scan is still O(n²).

**State: OPEN** (found 2026-10-16), each item to be re-adjudicated when its
mechanism is next touched.

### N90 — §4.5.1 for INTERIOR points is half built (matrix M-2)

**Paper.** §4.5.1 (`:661-664`, `:680-686`): remove the points between v0 and
v1, replace them with a new point and "restart the optimization by allowing
the points across the boundaries" — truncate a step that would leave S2 at
the boundary curve C_b, continue with S1's parameterization, solve q1/q2.

**Implementation.** Remove + midpoint + project is live
(`stage4_correct.rs:562`, `:12715-12747`) for cone+plane and torus pairs
only (the DRIFT scope). Truncation at C_b, the continuation on S1 and the
q1/q2 solve are absent: `stage4_truncate.rs:351` `max_in_domain_step` is
called only as a print (`stage4_correct.rs:7344`, "Report-only"). Spec
`yang_451_optimize_across_boundaries.md` §3.4/§9 parks it "until a customer
appears"; §4.5.2 compensates. D8 is HISTORICAL legacy only.

**Remediation.** Build the interior form; the loud ceiling's worklist
(T2 / boundary-domain survivors, `docs/yang_tail_triage.md` §"the loud
ceiling") is its first candidate population. Matrix 4.5-06, 4.5.1-04,
`s451 F2`. **State: OPEN** (found 2026-10-16). *Amendment 2026-10-18:*
three of those four T2 rows (P0005, P0020, R0070) convert without this
mechanism once the certificate's off-arc false fires are gone (N96) —
their real fires clear under §4.5.2 refinement; R0049's surviving fire
is unanchored, so the candidate population is unmeasured.
*Amendment 2026-10-22 (with N97):* R0049's fire was N97, not this
finding. Taking §4.3.2's closest-point step exposed this finding's first
measured population instead: P0005 (13 natural fires on a 45° cone against
gear-flank facets, CORRECT → ERROR under the step alone). Anchored on v20:
the closest point of cone ∩ B:131 lies 0.31 past crease 1077, while
cone ∩ neighbour has a point 1.070 away inside its own domain — Fig. 12.
**Truncation at C_b and the continuation on S1 are now BUILT for cone ∩
plane** (`stage4_correct::s451::cone_section_continue_across_crease`,
called from the cone-ellipse, -parabola and -hyperbola relocation loops):
a step that leaves its plane face across a crease whose far side is
again a plane is truncated where the divider vanishes and re-solved on
cone ∩ S1. A crease owned by the cone face, or with a non-plane far side,
declines and stays the certificate's (loud). **q1/q2 is not built:** a
continued vertex is not re-seated in S1's mesh or re-tagged onto S1's
conic, so one that SURVIVES the §4.5.3 sweep fires the domain certificate
and its run goes to §4.5.2 — never ships (measured on P0005: the natural
run's 13 continued vertices survive and fire; the adopted iter-1 run's two
were swept onto the crease junction). Pins:
`tests_unit/s451_interior_continue.rs` (P0005 v20 geometry; non-plane
neighbour declines; in-face step untouched). Corpus with N97: 356C / 0W /
13E / 5EE / 0T, P0005 held CORRECT. **State: OPEN** — q1/q2 and S1
re-seating, then the other pair families.
*Amendment 2026-10-23 — the 10-22 reading was WRONG, and the build is now
the paper's order.* P0005's 13 natural fires are not Fig. 12. Exact solve
on v20: its curve neighbours are converged — v18 on cone ∩ B:131, v27
EXACTLY at the triple point where the curve crosses crease 1077 — so the
true curve between them runs on B:131. v20's mesh position sits 1.0 off
the cone and only 0.30 from the crease, so its own §4.3.2 step overshoots
past the triple point. Continuing that step onto B:130 put v20 beyond v27,
which is a reversal. All 13 fires have this shape: one seam neighbour of
each continued vertex is the crease vertex. The deviation was in the ORDER:
the 10-22 build continued each failing point's own step inside the
relocation loop. The paper collects failures AFTER optimization, replaces
the region between two converged bounds by their MIDPOINT, and steps from
there (`:652-660`, `:676-680`). **Now built that way:** a cone-section
step that leaves its plane face is a RECORDED failure
(`RelocationCrossedCrease`, `stage4_correct.rs` cone-section loop, the three
conic loops folded into one over `s451::ConeSection`). The existing §4.5.1
planner, `s451_plan_repairs`, repairs it: it walks the own-curve bounds,
projects their midpoint, certifies the result, and applies the §4-I8
containment check.
The planner gained (a) a domain check on the midpoint's step, where a step
that leaves its face is Fig. 12 proper and DECLINES loudly ("continuation
on S1 needs q1/q2"); (b) a Parabola retag; and (c) clause 1 now declines
only a BOUNDARY reading (a count > 1, the Fig. 13 exclusion). A count of 0
is arrangement rounding, not a boundary: P0005 v443 is 1.1e-11 off its
plane against a 3.0e-12 band. The truncate-and-continue primitive
(`cone_section_continue_across_crease`) is UNWIRED and pinned for the q1/q2
increment. Measured: P0005's natural run now repairs 14 regions and is
adopted without §4.5.2 (6.9 s → 4.6 s). Corpus 356C / 0W / 13E / 5EE / 0T,
zero detail drift versus 0a98ce14. Pins: `tests_unit/s451_interior_continue.rs`
(P0005 v18/v20/v27: v20's own step leaves B:131; the bounds' midpoint step
stays on B:131 between them). *Census 2026-10-23 (full corpus, file-logged
at the record, repair and decline sites):* leave-face failures occur in
seven cases. P0005 (14), P0008 (4), P0009 (5), R0004 (4) and R0049 (1) all
REPAIR from their bounds' midpoint. P0015 (10) and P0029 (1) decline
because their own-curve chain ends before a converged bound ("0
continuations"), so they go to §4.5.2 as the paper prescribes and finish
CORRECT. **Zero** bounded midpoints leave their face, so q1/q2 has no
corpus customer. **State: OPEN** — q1/q2 for a bounded midpoint whose step
leaves its face (unmeasured; build when a customer appears, the primitive
is pinned); the other pair families.

*Amendment 2026-12-28 — measured on every surface pair; the midpoint
restart built for every pair; q1/q2 has a corpus population.*

**Measured (print-only census, corpus and rotation sweep; tree restored).**
Every failing point of every run — the collected relocation stops (T1) and
the boundary-point certificate's fires (T2) — read against the paper's
selector (`:652-660`): the surfaces of each operand it lies on (interior or
boundary point), the points its C_p span ends on, whether those two bounds
are on one surface pair, and whether the bounds' midpoint, stepped onto
that pair, crosses a crease of the region's faces.

| | corpus (1,345 runs) | sweep, reference + 4 motions (4,895 runs) |
|---|---|---|
| runs with certificate fires | 41, in 23 cases | 150, in 24 cases |
| boundary points (Fig. 13: §4.5.2's) | 79 | 269 |
| interior, two bounds on one pair, midpoint's step stays in its faces | 7 in 5 cases | 46 in 10 cases |
| interior, two bounds on one pair, midpoint's step leaves its face | 32 in 5 cases | 179 in 7 cases |
| interior, bounds not on one surface pair | 63 in 2 cases | 82 in 2 cases |

- The third row is the strategy-1 population the cone-section build could
  not reach: P0007 (cylinder × cylinder), P0046, P0057, R0095 (cylinder ×
  plane) and R0026 (cylinder × torus) on the corpus.
- The fourth row is Fig. 12 proper, so **q1/q2 has customers**: P0037
  (cylinder × cylinder, 9 points), R0032 (torus × cone, 16), P0049 (cylinder
  × cone, 4), P0045 (torus × plane, 2) and P0047 (plane × cylinder, 1) on
  the corpus; C0065 and P0007 join them under rotation. The 2026-10-23
  reading "zero bounded midpoints leave their face" was a reading of the
  cone-section records only.
- No exhausted run names a certificate fire, in the corpus or the sweep:
  §4.5.2 clears every one of these today. The deviation is the ORDER —
  the second strategy taken where the paper takes the first — and it has
  no outcome customer.

**Built (2026-12-28): the first strategy for a point that left its face, on
every surface pair** (`stage4_correct::s451::s451_plan_domain_repairs`,
`SectionStep`; spec `yang_451_optimize_across_boundaries.md` §16). After
the §4.5.3 sweep, every relocated vertex whose step crossed a crease of a
face it lies on — the certificate's own reading — is a failure. A region of
them repairs when each of its points is an interior point, it ends on
exactly two successfully optimized points, the region and both bounds are
on one surface of each operand, and the bounds' midpoint, stepped onto the
region's own curve (the circle, ellipse, cone-section or line record of its
relocation loop; the implicit pair where the curve has none), stays in
every face of the region. The points are collapsed onto one, which moves to
the new point and takes its curve parameter. Each region is planned on its
own: one that does not meet the clause is left as it is, the certificate
fires on it at the end of the stage, and §4.5.2 refines it (`:659-662`).
The same-point merge and the §4.3.4 refinement follow the repair.

- **Where it reads matters.** Read right after the relocation loops, the
  fires include the points the §4.5.3 sweep removes as reversed (a point
  that passed a junction along its curve): P0005 holds 5 such regions and
  P0020 24, and neither has one after the sweep. Repairing there put two
  twin regions on one point and turned both cases into loud non-manifold
  ERRORs (358C / 0W / 11E) — measured, and not what landed.
- **Corpus:** 360C / 0W / 9E / 5EE / 0T; `results.json` differs in one
  line, R0026's detail. Its two unions each had one fire (a cylinder ×
  torus point 5.5e-4 past the cylinder's rim, between two converged
  points 3.8e-3 apart); both now adopt at natural density with no rung.
  The pass repairs 29 regions in 7 cases (P0007 1, P0017 2, P0020 1, P0053 5, R0026 2, R0070 17, R0095 1) and declines
  132 in 39 (110 boundary points, 16 midpoints that leave their face, 5 with fewer than two bounds, 1 with no member that reaches the new point).
- **R0070:** the 17 points the §4.5.3 sweep leaves in place as unresolved
  reversals (their removal moves more than 2·d_ε) are interior points
  outside their face, bounded both ways. Repaired, the natural run's
  failures go from 59 to 23 (illegal intersections 40 → 4). The sweep's
  T7 records stand, so the run still refines; the corpus build is adopted
  at the same rung with an identical result. R0070, P0053, P0017 and P0020 repair regions only in runs that
  stop later in Stage 4, before the certificate is read — which is why
  the census above did not count them.
- **Rotation sweep** (373 cases × 4 motions, R0025 left out): 1,856 of
  1,865 lines identical, no status moving (1,389 OK / 97 ERR / 6 DIFF, as before).
  The nine are R0026 (reference and motions 0–2 adopt new meshes; motion 3 moves only in its
  distance to the new reference) and R0070 (reference and motions 1 and 2;
  motion 0 likewise). R0070's reference build takes rung 4 where it took
  rung 2 — the natural stop's under-resolution certificate reads the stop
  the repair leaves; motions 1 and 2 were not traced. Bodies and χ are
  unchanged in all nine.
- yang-rs suite green with 8 new pins
  (`tests_unit/s451_domain_region.rs`); rewrite tier green; CI's always-on
  harness suite green (106 binaries); WASM rebuilt. No per-case cost: the
  corpus's summed case time is within run-to-run spread.

**The Fig. 12 population read (2026-12-28, census; nothing built).** At
the planner's decline, 17 corpus regions in 7 cases: in 16 the truncated
midpoint continues onto the neighbouring face's surface and converges
inside that face, and q1 and q2 solve as two distinct three-surface points
between the bounds — Fig. 12 as drawn. The arc on S1 is 34 – 99 % of the
chord between the bounds; the dip past the crease is 30 to 60,000 times
smaller than the mesh edge there. In every one of the 16 the mesh
polyline lies exactly one triangle layer from the crease chain, on S2
alone, in the full arrangement. One R0032 region has a bound at the
crossing and stays §4.5.2's. The strip's rungs do not line up with the
crossings (11 of 16), so the seating is a re-mesh of a window — the
strip, the far fan and S1's first row — into five polygons (spec
`yang_451_optimize_across_boundaries.md` §17).

**The seating's mesh primitive built, NOT WIRED (2026-12-28).**
`stage4_correct::s451_seat::seat_across_boundary` takes one region
collapsed to one point, its two bounds, q1, p and q2, and changes the
arrangement between the bounds: the other operand's triangles on the
polyline are split at q1 and q2 (the §4.3.4 refinement's split), the
region's point moves to p, and X's window is replaced by the strip left
of q1 and right of q2 (S2), the far side down to the crease (S2), the cap
`q1, p, q2` (S1, with the far side's side label — the two meet across the
crease with no sheet between them) and S1's first row less the cap. Each
polygon is triangulated by ear clipping on its side of the crease; any
check that fails returns an error and changes nothing. Pinned on flat
strips with the measured rung positions (`tests_unit/s451_seat.rs`, 11
tests: one crease edge, a rung past both crossings, a crease vertex
between the crossings, the border run backwards, four declines, the ear
clipper). Not pinned, and its declines today: a crossing that stands on
a crease vertex (3 of the 16 regions), a face one triangle deep on both
sides of the curve (P0049). No production path calls it; the planner
still declines a midpoint whose step leaves its face, so no build
changes.

**Still open.** (1) Truncation at C_b, the continuation on S1 and q1/q2
(`:680-689`), for the fourth row above — a region whose midpoint's step
leaves its face declines, as before. (2) The cone-section records keep the
earlier planner (`s451_plan_repairs`), ahead of the sweep and
all-or-nothing across the run; their failing points are unmoved, the
others are moved, and one planner for both is a later step. (3) A repaired
point's T7 record is not read again (R0070). **State: OPEN.**

*Amendment 2026-12-30 — Fig. 12 wired: truncation at C_b, continuation on
S1, q1/q2 and the seating (`:680-689`; spec
`yang_451_optimize_across_boundaries.md` §18).*

**Built.** A region that meets the clause above and whose midpoint's step
leaves a face is planned by `stage4_correct::s451::s451_plan_seat`, not
declined:

- The one face the step leaves is S2, on operand X; the crossed crease
  names its neighbouring face S1 from the B-Rep. The step is cut where it
  meets the crease's divider and that point is taken onto S2 ∩ S1 — `p_b`
  on C_b (`:680-683`).
- From `p_b`, §4.3.2 on S1 and the other operand's surface gives `p`
  (`:683-686`), which must be on both, inside S1's face and inside the
  other operand's faces.
- q1 and q2 are the three-surface points of S2, S1 and the other surface,
  by Newton from each bound (`:688-689`), in order `v0, q1, p, q2, v1`
  along the bounds' chord.
- The apply (`stage4_correct.rs`, after the midpoint repairs) works on a
  copy of the mesh and its per-triangle arrays: the region's points
  collapse onto one, `seat_across_boundary` re-meshes the window, and every
  triangle on the three points is checked non-degenerate. A failure
  discards the copy and the region stays as it was — the certificate fires
  on it at the end of the stage and §4.5.2 refines it (`:664-666`). On
  success p's entry position becomes `p_b`, so the certificates read the
  step the paper takes. The same-point merge, the §4.3.4 refinement of the
  new arcs (`:632-633`) and the §4.4.1 update follow.

**Two readings made here, both unsigned.**

1. *Which side of C_b p is on is read from the mesh, not from the crease's
   divider.* The first build required `mid → p` to cross the divider the
   full step crossed. P0047 refuted it: at a square edge the divider (the
   plane through the edge along S2's normal) is S1's own plane and p lies in
   it; at an acute edge p is on the region's side. The seating's cap
   `q1, p, q2` must triangulate positively on S1's own triangles, which a
   point on the wrong side of the crease cannot.
2. *An arc on S1 below the model tolerance is not seated.* `|q1 q2|` or
   `|p_b p|` at or below `TAU_MODEL·(1 + scale)` declines: by §4.3.3
   (`:535-536`) the three points are one point of the curve. The band is
   N56's (its reading as d_p signed 2026-11-30, its `(1 + scale)` factor
   not); applying it to an arc on S1 is the new reading. No measured
   region is near it.

**Measured** (baseline and wired from two release binaries of one tree).

- **Corpus: 360C / 0W / 9E / 5EE / 0T**, `results.json` identical but
  P0046's detail string. Six regions seated in three cases; every case of
  the Fig. 12 population CORRECT before and after:

  | case | regions planned | seated | declined by the mesh | effect on the run |
  |---|---|---|---|---|
  | P0047 | 1 | 1 | — | the ×2 run emits with 0 failures for 5; adopted one rung earlier |
  | P0046 | 2 | 2 | — | the ×2 run's failures 3 → 1 |
  | R0032 | 6 | 3 | 3 | the ×2 run's failures 6 → 3 |
  | P0037 | 2 | 0 | 2 | none |
  | P0045 | 2 | 0 | 2 | none |
  | P0007 | 1 | 0 | 1 | none |
  | P0049 | 0 | — | — | the planner declines: q2 lies past its bound along the chord |

  No failure appears that the baseline run did not have. Stage 5 types the
  two new junction points and the three arcs from the mesh alone: P0047's
  seated run passes every oracle, the on-surface ones included. S1 is a
  plane in P0047 and a cone in P0046 and R0032.
- **Rotation sweep** (373 cases × reference + 4 motions, R0025 left out):
  1,389 OK / 97 ERR / 6 DIFF on both builds; 1,853 of 1,865 lines
  identical. The twelve are P0046 ×5, R0032 ×5 and P0047 ×2 — hash and the
  late digits of the render-mesh volume, every one OK both times. Over the
  sweep's builds 32 regions seat (R0032 16, P0046 9, P0049 5, P0047 2) and
  43 decline at the mesh (R0032 15, C0065 8, P0045 8, P0037 7, P0007 5).
- yang-rs unit suite 1,154 passed (3 new pins in
  `tests_unit/s451_domain_region.rs`: the continuation and crossings on a
  folded sheet, a midpoint that stays, an arc below the model tolerance);
  rewrite tier green; CI's always-on harness suite green (106 binaries,
  689 passed); WASM rebuilt.

**Still open.** (1) The window forms the seating declines: a crossing that
stands on a crease vertex (P0007, P0037), a window that is not a disc
(P0045, R0032), a polygon with no triangulation on its side of the crease
(R0032's cone flanks — the ear clipper works against one averaged normal).
Each is left to §4.5.2 today, which clears it. (2) The paper inserts three
points into a curve and §4.4.1 rebuilds the faces; the window re-mesh is
this code's form of that because its curve is the arrangement's edge
chain — it goes when the update takes a curve as input (F5b, with N106).
(3) The transit is an implicit-surface solve, not S1's parameterization
(matrix `4.5.1-06`, D14). (4) The cone-section records keep
`s451_plan_repairs`, which still declines a midpoint that leaves its face.
(5) The two readings above want the owner's signature. **State: OPEN.**

*Amendment 2026-12-30 (second) — the seating's window read from the mesh
(spec §19).*

The eight regions the primitive declined were dumped before anything
changed (the table above is the count; this day's first log rows said
nine). Three had both crossings ON crease vertices (Stage 1 had put a
tessellation vertex there: P0007, P0037 ×2); one had a strip that reaches
the crease at the chain's end vertex only (R0032); and four had `p`
outside S1's face — on S1's surface past the crease (P0045 ×2 at a 60°
edge, R0032), or past S1's far edge: 1.4 into a face 1.0 wide whose first
row under the crease is a sliver of that width, with no crease of S1
fired (R0032; a seam of one surface is not in the crease index, and the
edge's kind was not read). None was a cone flank's normal, which
the first amendment guessed.

**Built** (`stage4_correct/s451_seat.rs`).

- A crossing within roundoff of a crease vertex is that vertex: nothing is
  added, the crease is not split, and the other operand's triangles on the
  polyline edge are split at the crease vertex. Only the points the
  seating placed are `moved` and checked.
- A strip that reaches the crease only at an end of the chain is closed
  through that vertex's S2 triangles.
- S1's part of the window grows across every edge the arc `q1, p, q2`
  crosses (at most 16 triangles), so the next item reads S1's face and
  not its first row. No corpus region seats by it: the one whose row is
  a sliver has `p` past the face.
- `p` must lie in one of S1's triangles of the window. This IS reading 1
  above ("which side of C_b p is on is read from the mesh"), said once and
  with its own message instead of through the cap's triangulation; it
  stays unsigned. A `p` outside them means the continuation left S1 again,
  which is `:664-666`'s "after crossing boundaries the optimization still
  fails" — §4.5.2's.
- A triangle of the other operand on both polyline edges is triangulated
  as the polygon `v0, q1, p, q2, v1`: on a straight arc (a plane's section
  of a plane) the corner `q1, p, q2` has no area.

**Measured.** Corpus 360C / 0W / 9E / 5EE / 0T, `results.json`
byte-identical; 10 regions seat (6 before) and 4 decline, each with the
"outside S1's triangles" message. P0037's natural run goes from 6 failures
to 1, P0007's from 4 to 2, R0032's from 22 to 20; every case adopts at the
rung it did and gives the same solid. Rotation sweep 1,389 OK / 97 ERR /
6 DIFF, all 1,865 lines identical; over its builds 51 regions seat (32
before) and 27 decline (43 before: C0065 8, P0045 8, R0032 11). Pins
`tests_unit/s451_seat.rs` (15).

**Still open.** The recorded-failure planner `s451_plan_repairs` is its
own code, cone + plane and torus only: over the corpus it plans 41 regions
in 10 cases and declines two on another surface pair (C0065, P0045 — both
CORRECT through §4.5.2), and its "step leaves its face" branch, which
would go to `s451_plan_seat`, is taken by no corpus run. The two readings
above are unsigned. State: OPEN.

*Amendment 2026-12-30 (third) — one planner (spec §20).*

`s451_plan_region` is the first strategy for one erroneous region; the
failures the relocation recorded and the points that converged outside
their face are both planned by it, on whatever surface pair the region
lies on. `s451_plan_repairs` keeps its place (before the sweep) and its
batch rule; its region is now the walk on the intersection polyline
(`IsectGraph::cp_span`), and its cone + plane arm, torus arm and
three-surface solve are deleted. That solve relocated a boundary vertex
onto three surfaces under the first strategy, which `:635-638` excludes
(matrix `4.5.1-09`, which this resolves): a point in two faces of one
operand now declines.

**Measured.** Print-only, both planners in one build: the same survivor
and point on all 42 regions the old planner planned, the same declines,
and a Fig. 12 plan on C0065's two regions (refused before as another
surface pair). The torus arm planned nothing over the corpus. Switched:
corpus 360C / 0W / 9E / 5EE / 0T with `results.json` byte-identical; the
rotation sweep's 1,865 lines identical. Pins
`tests_unit/s451_domain_region.rs` (`a_recorded_failure_*`,
`one_region_that_declines_sends_every_recorded_failure_to_refinement`).

*Amendment 2026-12-30 — a region that declines goes to refinement on its
own.* The paper chooses between its two strategies region by region
(`:659-667`: "For each erroneous region … If such bound cannot be found or
after crossing boundaries the optimization still fails, we increase the
mesh resolution locally"). `s451_plan_repairs` answered one decline by
discarding every plan of the relocation and recording EVERY failure for
§4.5.2, so the faces of a region the first strategy does answer were
refined on another region's account.

**Built.** The planner returns the recorded failures of the regions it has
no plan for (`S451DomainPlans::declined`) beside the plans of the others.
The stage seats each Fig. 12 region on a copy of the state the regions
before it left, so a seat the mesh does not take is that region's decline
and no other's. When any region declined, only those failures are recorded
as §4.5.2 sites (`record_collected_spans`, spans still measured against
every failure) and the first of them is the error returned. Nothing is
applied then: the stage cannot complete with an unrepaired failure, and
the refinement rebuilds the meshes — that the answered regions' repairs
are made again on the next rung is §4.5.2's missing locality (N62, L3),
not this entry's.

**Measured.** Corpus 360C / 0W / 9E / 5EE / 0T, `results.json`
byte-identical. Six relocations had a declined region (P0015 ×3, P0029,
P0045, C0065); two of them, both in P0015, had regions planned beside it
(four and two): its natural build records 4 failures for 8 and the same
body is adopted. Rotation sweep: all 1,865 lines identical; over its builds 22 relocations
have a declined region, ten of them (P0015's five builds, two each) with
regions planned beside it — 31 in all. Pins
`tests_unit/s451_domain_region.rs`
(`a_region_that_declines_leaves_the_other_regions_their_plans`,
`one_region_that_declines_sends_every_recorded_failure_to_refinement`).

**Still open.** The two readings above are unsigned. State: OPEN.

### N91 — Tangent points, small loops and sub-band contacts are not resolved (matrix M-3)

**Paper.** §4.3 (`:485-492`): Newton is used "only for tangential points and
points gliding on boundary curves"; §4.2 seeds "a single tangential point"
and small loops (`:499-501`), traced from a seed (`:598-601`, Fig. 10(c)).

**Implementation.** The pair Newton REFUSES tangency
(`stage4_relocate.rs:340`: `det ≤ rank_eps` ⇒ `None`, a STOP) and is the
method for generic torus / pair points — the paper's method choice inverted
at tangency (N7 records the closed-form substitution, not the inversion).
Tangent points exist only as a cylinder × cylinder Stage-1 mint
(`boolean/tangency.rs:78`). No small-loop tracing, no Fig. 10(c) seeding,
and T6's floor (N89 item 2) excludes contacts that touch without crossing.

**Remediation.** A tangent-point solve (Newton on the tangency condition)
and seeded loop tracing; P0026 (a minted exact tangency, ADJUDICATED loud)
and the loud-ceiling worklist are the measured customers. Matrix 4.2-20,
4.3-08, `s43 F3`/`F4`, `s42 F3`. **State: OPEN** (found 2026-10-16).

**Amendment (2026-10-27, roadmap F4 Step 2 — §4.3 tangency-point Newton landed;
design `specs/yang_43_tangency_newton.md`).** Implemented `stage4_tangency.rs`
for Yang §4.3.1 (`refs/text/yang2025_hybrid_boolean.txt:479-492` R), §4.3.2
(`:501-505` R), §4.3.3 (`:518-540` R, `:567-569` L) and Appendix C
(`:1232-1250` R): pole-free, seam-free, arc-length-scaled `LocalSurfaceChart`
across all five analytic surfaces (`Plane`, `Cylinder`, `Cone`, `Sphere`,
`Torus`), deterministic one-sided Jacobi `thin_svd`, Appendix C 4-parameter
`solve_parametric_pair_newton`, and coupled `5×4` tangency Gauss–Newton
`solve_tangent_point_newton` on `[s_1(u,v) - s_2(s,t); n_1(u,v) - σ·n_2(s,t)] = 0`
classifying `TangencyKind::{IsolatedKiss, IsolatedSaddle, TangentCurve}` from
SVD rank and the `2×2` relative second fundamental form `det(ΔII)` while
refusing 2D coincident surfaces (`rank ≤ 2`) and separated near-misses. Wired
into `stage4_relocate::relocate_onto_implicit_pair` at collinear-normal
degeneracy (`det ≤ rank_eps`) via `solve_isolated_tangent_point_near`: isolated
0D tangencies (`IsolatedKiss`, `IsolatedSaddle`) converge to machine precision,
while 1D tangent curves (`P0026`) and 2D coincident tori
(`m5_surface_pair_tangent_none_at_tangency`) keep returning `None` (loud STOP).
Pins: `tests_unit/s43_tangency_newton.rs` (5 tests: all five surface charts vs
central differences; `C0058` 30° Steinmetz, Viviani `R_A - R_B`, external
`R_A + R_B` + mesh-seeded discovery; sphere–plane kiss including poles;
torus–plane outer kiss, inner Booth-lemniscate saddle and bottom tangent circle;
`C0116` `CurvePoint` classification). Suites: `yang-rs` 1,526 / 0, `kernel-v2`
869 / 0. Canonical corpus (release, 8 jobs, 900 s; wall 1092.1 s): **360C / 0W
/ 9E / 5EE / 0T over 374**, zero category moves and zero detail drift.

**Amendment (2026-10-27, roadmap F4 Step 2b — Stage-1 `cyl_cyl_tangent_points`
closed form retired).** Deleted `cyl_cyl_tangent_points` from
`crates/yang-rs/src/boolean/tangency.rs` and wired `tangent_overrides`
(`tangency.rs:604`) to query `stage4_tangency::discover_operand_pair_tangent_points_newton`
(`refs/text/yang2025_hybrid_boolean.txt:489-492`, `:518-540` R) for non-parallel
canonical cylinder tubes, while keeping the 1D parallel-axis `mint_generator`
and `mint_crossing_rulings` arms (`P0026`'s adjudicated minted 1D tangency
stays `ERROR`). Updated the six `s433_*` point-tangency pins in
`tests_unit/s433_tangent_relocation.rs` (plus `s433_generator_declines_coaxial_and_crossing_axes`)
to drive `discover_operand_pair_tangent_points_newton`, and made seed
deduplication / root merging in `discover_operand_pair_tangent_points_newton`
strictly scale-covariant (`0.25·reach`, `TAU_MODEL·(1+scale)`). Suites: `yang-rs`
1,526 / 0 (8 ignored), `kv9_cyl_cyl_special` (`steinmetz_union_exact_volume`
et al.) 8 / 0. Canonical corpus (release, 8 jobs, 900 s; wall 1112.02 s):
**360C / 0W / 9E / 5EE / 0T over 374**, zero category moves (all five Steinmetz
saddle-tangency cases `C0058`, `F0056`, `F0057`, `F0058`, `F0060` hold
`SUPPORTED_CORRECT`) and zero `results.json` drift.

**Amendment (2026-10-27, roadmap F4 Step 3 — `GaussMap` admission + Bajaj
small-loop tracing + §4.3.4 midpoint refinement + §4.4.1 / Fig. 11(c) local
chart CDT landed).** Extracted the closed-form conservative `GaussMap`
primitive for all five analytic surfaces (`crates/yang-rs/src/gauss_map.rs`)
from parked branch `agy/f4-n92-gaussmap` (`1519f6ed`) and built
`crates/yang-rs/src/stage4_small_loop.rs`:
1. Detects connected `< 2d_ε` non-crossing triangle proximity areas uncaptured
   by the Stage-2 arrangement (`§4.2.1` Eq. (1) `:456-461` L) and admits them
   unconditionally by `GaussMap::overlaps` (`§4.2.2` `:440-446` R, zero
   trim-boundary exemption — resolving **N92**).
2. Optimizes each admitted seed on `(S_A, S_B)` via `solve_and_classify_seed`
   with a second-order Sederberg collinear-normal interpenetration escape
   (`quadratic_collinear_loop_escape`), traces closed interior small loops from
   `CurvePoint` seeds via Bajaj et al. 1988 curvature-adaptive marching +
   orthogonal-plane Newton correction (`§4.3.3` `:567-573` L, `:598-601`), and
   refines every chord by parameter-midpoint Newton until
   `paper_chain_sample_redundant` holds (`§4.3.4` `:575-593` L).
3. Solves exact Fig. 11(c) interior surface cap points `c_a ∈ S_A`, `c_b ∈ S_B`
   along the loop's common normal axis (`solve_common_axis_interior_caps`) and
   splices `r_A = r_B = r` + near-vertex clearance + interior caps into both
   Stage-1 meshes via local chart CDT (`§4.4.1` `:546-570` R).

**Amendment (2026-10-27, roadmap F4 Step 4 — exact Fig. 10(c) barycenter seeding
+ `:502-506` L curve-redundancy removal landed).**
1. Replaced closest-point pair seeds in both `stage4_small_loop::discover_small_loop_candidate_areas`
   (upgraded from `O(n²)` to `O(9 n log n)` vertex-pair union-find) and
   `stage4_tangency::discover_operand_pair_tangent_points_newton` with the
   paper's exact Fig. 10(c) prescription (`refs/text/yang2025_hybrid_boolean.txt:471-473` R,
   `:491-499` L): locate the triangle `T` on the left surface nearest to the
   right surface, compute `p = barycenter(T)`, and find the exact closest point
   `q` to `p` on the right face's mesh `M_B`, paired with per-coordinate
   curvature/linear step caps (`LocalSurfaceChart::step_caps`) and sphere
   equatorial re-centering (`LocalSurfaceChart::recenter_sphere_if_needed`)
   (`4.2-17` `DEVIATES → FAITHFUL`, `4.3-12` `MISSING → FAITHFUL`).
2. Implemented §4.2.2 (`:502-506` L) curve-redundancy removal in the small-loop
   pass (`is_redundant_with_solved_curves` in `stage4_small_loop.rs`; `4.2-19`
   remains `PARTIAL` while T6 crossing census still uses topological
   `RingCapture`).
Remaining couplings outside pure §4.3 optimization keep **N91** `OPEN`:
non-cylinder 0D tangent mesh insertion (`N82`, milestone F2/F1), post-collapse
single-survivor census on mesh-crossing chains (`N81`, milestone F3), open
boundary-clipped sub-band grazes (`N89` item 2), and external 0D solid kiss
non-manifold policy (`C0107`–`C0109`).

**Amendment (2026-10-27, review fixes B1, S2, S4, S5, S6, S7, S8 — tangency &
Gauss-map hardening).**
1. **B1 (`stage4_relocate.rs:318-442`, `stage4_tangency.rs:1839-1878`):**
   Removed the post-loop non-convergence retry in `relocate_onto_implicit_pair`
   so `MAX_ITERS` exhaustion returns loud `None` (`pair_newton_max_iter`,
   `:435-441`). Kept the `det <= rank_eps` (`:400`) delegation to
   `solve_isolated_tangent_point_near` strictly as §4.3.3's normal-comparison
   handoff (`yang2025_hybrid_boolean.txt:536-540` R, `:567-569` L) when
   `sin²θ <= MIN_FEATURE_SIZE² = 10^{-12}` (`sin θ <= 10^{-6}` rad, `:745` R),
   bounded by the scale-relative trust-region radius
   `ISOLATED_TANGENT_DRIFT_RADIUS_FRAC * min(r_A, r_B)` (`0.25 · r_min`, zero
   absolute floor; checked against both iterate `x` and seed `p`).
2. **S2 (`stage4_tangency.rs:1798-1836`):** Reordered `solve_and_classify_seed`
   to the paper's §4.3.3 order (`:536-573`): `solve_parametric_pair_newton`
   (`:1191`) runs FIRST (early-exiting only on exact `gap == 0.0`, accepting
   line-search steps only on strict decrease `try_gap < gap`), THEN surface
   normals are compared against `TANGENT_NORMAL_ANGLE_TOL = 1e-6` rad (`:38`,
   `:745` R). Non-collinear normals (`> 10^{-6}` rad) return `CurvePoint`;
   collinear normals test 2D coincidence via chart perturbation
   `surfaces_coincident_2d` (`CoincidentSurfaces`) and run
   `solve_tangent_point_newton` (`:1376`), returning `Tangent` on isolated 0D
   roots (`rank == 4`) and a loud `TangencySolveFailed` (never
   `NoIntersection`) if collinear normals fail 0D tangency Newton or hit a 1D
   `TangentCurve`.
3. **S4 / S5 / S6 / S7:** Removed `(Surface::Plane, Surface::Plane)` pre-skips
   from `solve_tangent_point_newton` and
   `discover_operand_pair_tangent_points_newton`; reverted the unrelated
   `ssi_rs::intersect` cache from `stage3_ssi.rs`; restored `#[cfg(test)]
   cyl_cyl_tangent_points` (`boolean/tangency.rs:61`) strictly as a test-only
   oracle and pinned mesh-seeded Newton discovery across a 180-case /
   150-tangent-point sweep (`s43_newton_discovers_every_closed_form_cyl_cyl_tangent_point_across_sweep`,
   `tests_unit/s43_tangency_newton.rs:935`); reverted all `s433_*` pin
   tolerances in `tests_unit/s433_tangent_relocation.rs` back to `1e-15` via
   one-time near-convergence chart re-anchoring in `solve_tangent_with_sign`.
4. **S8 — Non-paper constants in `gauss_map.rs` and `stage4_tangency.rs`
   (all length/area floors removed; every geometric bound is scale-relative):**
   - `gauss_map.rs:30-76`: `MAX_GAUSS_REGIONS = 4` (fixed stack region budget
     covering azimuth `> π` × torus equator splits without merging loss);
     `FP_ANGLE_GUARD = 64·ε_mach` and `CONE_APEX_REL_TOL = 64·ε_mach`
     (IEEE-754 trig/basis rounding guards preventing false negatives on
     boundary-tangent Gauss maps); `CAP_MERGE_TANGENT_MIN_NORM = 1e-12`,
     `SINGULAR_LOCUS_REL_TOL = 1e-12`, `SPHERE_LAT_POLE_GUARD = 1e-12`,
     `FULL_REV_ANGLE_GUARD = 1e-12`, `TORUS_BAND_ANGLE_EPS = 1e-15`,
     `SPHERE_HEMISPHERE_MIN_DOT = 1e-12`, `MAX_ORIGIN_FP_PAD = 1e-4`,
     `DEGEN_TRI_CROSS_REL_TOL2 = 1e-28` (dimensionless/angular guards on `S²`
     cap merging, coordinate-singularity widening, full-revolution clamping,
     and collinear-triangle projection).
   - `stage4_tangency.rs:47-186` (beyond paper-named
     `TANGENT_NORMAL_ANGLE_TOL = 1e-6` `:38` and `PROXIMITY_BAND_FACTOR = 2.0`
     `:42`): local-chart domain & singularity guards
     `CHART_SINGULAR_REL_TOL = 1e-12`, `CHART_PROJECT_AXIS_REL_TOL = 1e-15`,
     `CONE_PROJECT_NAPPE_REL_TOL = 1e-9`, `CHART_MAX_NON_WRAPPING_ARC_RAD = 2.2`
     (`< π` seam guard), `CONE_APEX_STEP_FRAC = 0.75` (keeps `s_0 + v > 0`),
     `SPHERE_RECENTER_LAT_RAD = 0.8` & `SPHERE_MAX_CHART_LAT_RAD = 1.48`
     (`< π/2` pole-free sphere chart); Jacobi SVD & Gram cutoffs
     `SVD_MAX_SWEEPS = 20`, `SVD_OFFDIAG_REL_TOL = 1e-15`,
     `GRAM_DET_REL_TOL = 1e-24`, `SVD_ZERO_SIGMA_TOL = 1e-14`,
     `PAIR_SVD_REL_CUTOFF = 1e-14`, `TANGENT_SVD_REL_CUTOFF = 1e-12`,
     `TANGENT_RANK_REL_TOL = 1e-9` (`rank == 4` vs `3` vs `<= 2`); damped
     Newton budgets & step caps `PAIR_NEWTON_MAX_ITERS = 56`,
     `TANGENT_NEWTON_MAX_ITERS = 36`, `NEWTON_LINE_SEARCH_HALVINGS = 10`,
     `PAIR_CURV_STEP_CAP_RAD = 0.75`, `TANGENT_CURV_STEP_CAP_RAD = 0.85`,
     `LINEAR_STEP_CAP_FACTOR = 2.0`, `LINE_SEARCH_DRIFT_SLACK = 2.0`,
     `STATIONARY_GRAD_REL_TOL = 1e-13`, `STEP_NORM_REL_TOL = 1e-15`,
     `PAIR_GAP_MACHINE_EPS_MULT = 16.0`, `TANGENT_GAP_MACHINE_EPS_MULT = 4.0`,
     `TANGENT_ANG_MACHINE_EPS_MULT = 8.0`, `TANGENT_SIGN_LOCK_COS = 0.75`,
     `TANGENT_SOLVER_MAX_ANGLE_RAD = 1e-9`,
     `TANGENT_REANCHOR_GAP_REL_TOL = 1e-6` &
     `TANGENT_REANCHOR_ANGLE_RAD = 1e-4`; Sederberg collinear-normal quadratic
     interpenetration escape `ESCAPE_MAX_COLLINEAR_ANGLE_RAD = 1e-4`,
     `ESCAPE_MIN_NORMAL_GAP_FRAC = 1e-12`,
     `ESCAPE_MIN_CURVATURE_GAP_PROD = 1e-18`,
     `ESCAPE_OFFDIAG_REL_TOL = 1e-15`, `ESCAPE_ACCEPT_GAP_FRAC = 0.9`; 2D
     coincidence chart probe `COINCIDENCE_PROBE_STEP_FRAC = 0.05`; and
     scale-relative relocation trust region
     `ISOLATED_TANGENT_DRIFT_RADIUS_FRAC = 0.25`.

**Amendment (2026-10-28, review fixes B2, S1, S3, S4, S8, S9, S10 — small-loop
pipeline, collars, general curve evaluation, ORDER & constants).**
1. **S1 (`stage4_small_loop.rs:1186-1255`, `crates/kernel-v2/src/tessellate/developable.rs:2467-3267`):**
   In `solve_common_axis_interior_caps` (`stage4_small_loop.rs:1251-1254`), when
   the common-axis sheet separation satisfies
   `|t_A - t_B| < MIN_FEATURE_SIZE · scale`, `CapPlanOutcome::SubMinFeatureTwinSheet`
   suppresses sub-`MIN_FEATURE_SIZE` twin-sheet emission (`C0118` at `1e-8` m
   returns to its baseline 6-face union with 0 `SurfacePair` twin-sheet edges
   and 0 non-manifold render edges; pinned by
   `crates/kernel-v2/tests/f4_small_loop_collar_render.rs` and
   `s422_gauss_map::small_loop_pass_zero_resolves_c0116_and_preserves_sub_feature_c0118`,
   RED-verified on base `main` `a236e510` for **S10**). Removed the
   `{0.25, 0.75}` reflection-asymmetric phase stagger and canonical-anchor phase
   shift from `insert_graded_hole_collars` (`developable.rs:2467-3267`), while
   retaining the phase-stagger-free graded collar (`{0.0, 0.5}` standard
   equilateral stagger) because removing it on `C0116` (`0.01`-deep real small
   loop, `ds_0 ≈ 1.4e-3 << w_facet ≈ 0.049`) was measured to produce `17`
   non-manifold `f32` render edges on the `θ = 0 / 2π` cylinder seam (Pass-4
   Rivara LEPP bisects needle spokes from the hole into 16 splits on one side of
   the seam while leaving `[0, 2]` unsplit on the twin side). All collar
   constants are derived from equilateral lattice geometry (`target_max = du =
   (√3/2) · w_facet`, `dv_belt = (3/4) · w_facet`, `Δoffset_k = (√3/2) · ds_k`)
   with scale-relative `(ε_mach · patch_scale)²` segment guards.
2. **S3 (`stage4_small_loop.rs:753-817, 2370-2833`, `stage4_tangency.rs:1797-1836, 1965-1973`, `boolean.rs:1931-1935`):**
   Every Gauss-admitted candidate area that fails seed classification
   (`TangencySolveFailed` when collinear normals fail tangency Newton, or
   uncaptured `IsolatedSaddle`), Eq. (1) area containment, boundary-crease
   domain check, `ssi_curve_supports_point`, Bajaj tracing / §4.3.4 refinement,
   Fig. 11(c) cap construction, local chart CDT splice planning, or exterior
   non-crossing records a §4.5 `FailureSite` (`FailureTrigger::RelocationDiverged`
   naming `(face_a, face_b)`) via `record_small_loop_failure` (`:2370`), while
   collinear-normal non-crossing tangencies (`IsolatedKiss`, `TangentCurve`,
   e.g. `C0042` / `C0043` parallel cylinder generators; `:567-573` L) do not
   enter Bajaj loop tracing or spurious §4.5.2 refinement, and
   `discover_operand_pair_tangent_points_newton` (`:1967-1973`) skips 2D
   coincident face pairs uniformly via `surfaces_coincident_2d`.
   `subdivide_segment_s434` (`:769`) returns loud `false` at
   `depth >= MAX_S434_SUBDIVIDE_DEPTH = 12` on any unrefined chord `> 2 d_p`,
   and `register_spliced_loop_edges_in_arrangement` (`:2741`) records a
   `FailureSite` and returns
   `Err(YangError::Stage4RegionInvalid { reason: LocalRefinementRequired, .. })`
   if any spliced chord fails to match ≥1 arrangement edge.
3. **S4 & B2 (`geom.rs:961-1188`, `stage4_small_loop.rs:327-544, 2011-2355`):**
   Removed all `Surface::` and `SsiCurve::` variant checks and `(Plane, Plane)`
   pre-skips from `stage4_small_loop.rs`, and retired the unnamed `3·d_p` and
   `10²·d_p` redundancy radii. `ssi_curve_supports_point` (`:2011`) and
   `is_redundant_with_solved_curves` (`:2313`, reading both `la.intersection_edges`
   and shared operand edges in `la.mesh` via `collect_solved_face_pair_segments`
   `:2246`) evaluate exact 3D distance `≤ d_p` uniformly via
   `geom::ssi_curve_point_distance` (`:961`) and
   `geom::ssi_curve_solved_distance` (`:1147`, dispatching multi-branch
   `SurfacePair` component membership to
   `surface_pair_connected_component_distance` `:2116` + orthogonal-plane
   `arc_chord_curve_distance` `:2047`). Matrix row `4.2-19` stays `PARTIAL`
   (T6 crossing census still uses topological `RingCapture`).
4. **S9 — `ORDER` deviation (`boolean.rs:1916-1944`):** When
   `resolve_and_splice_small_loops` splices ≥1 small closed loop into `(M_A, M_B)`,
   `boolean_once_timed` re-runs Stage 2 (`backend.labeled_arrangement` `:1929`)
   on the updated meshes and registers the shared loop chords in
   `la.intersection_edges` (`:1931`), whereas Yang §4.3–§4.4.2 (`:546-579` R)
   optimizes all curves and updates `(M_A, M_B)` once in §4.4.1 before a single
   inside/outside classification pass (`N80`). Recorded as `ORDER` in matrix
   rows `4.2-18`, `4.3-20`, `4.4-14`, and the §4.2 / §4.3 / §4.4 order tables.
5. **S8 — Non-paper constants in `stage4_small_loop.rs` and `geom.rs` (all
   absolute length/area floors removed; every geometric bound is scale-relative):**
   - `stage4_small_loop.rs:68-280`: proximity band `SMALL_LOOP_MODEL_BAND_MULT = 2.0`
     (`2·d_p` around `d_ε(A) + d_ε(B)`); orthogonal-plane corrector
     `MAX_ORTHO_CORRECTOR_ITERS = 24`, `ORTHO_MACHINE_RES_EPS_MULT = 16.0`,
     `ORTHO_SVD_LEADING_SV_MIN = 1e-14`, `ORTHO_SVD_COND_TOL = 1e-10`,
     `ORTHO_STEP_CONV_EPS_MULT = 4.0`, `MAX_ORTHO_LINE_SEARCH_HALVINGS = 8`,
     `LINE_SEARCH_SHRINK = 0.5`; §4.3.4 subdivision `S434_MIN_CHORD_DP_MULT = 2.0`
     (a chord `≤ 2 d_p` has no interior point `> d_p` from both ends, `:535-538` R),
     `MAX_S434_SUBDIVIDE_DEPTH = 12` (`4096` sub-segments max, loud failure),
     `S434_MIDPOINT_CHORD_FRAC_MAX = 0.95`; Bajaj closed-loop marching
     `MAX_BAJAJ_STEPS = 512`, `BAJAJ_CURVATURE_FLOOR_REL = 1e-12` (`κ·scale` floor),
     `BAJAJ_TARGET_TURN_RAD = π/16` (`~32` steps per closed loop),
     `BAJAJ_MIN_NOMINAL_STEP_DP_MULT = 0.5`, `MIN_LOOP_VERTS = 4`,
     `BAJAJ_PRE_CLOSE_MIN_TURN_RAD = 1.45π`, `BAJAJ_PRE_CLOSE_DIST_STEP_MULT = 1.35`,
     `BAJAJ_PRE_CLOSE_COS_MIN = 0.75`, `BAJAJ_SLOWDOWN_DIST_STEP_MULT = 2.2`,
     `BAJAJ_SLOWDOWN_ALONG_FRAC = 0.5`, `BAJAJ_SLOWDOWN_COS_MIN = 0.4`,
     `BAJAJ_SLOWDOWN_STEP_FRAC = 0.55`, `MAX_BAJAJ_STEP_HALVINGS = 8`,
     `BAJAJ_MIN_STEP_DP_MULT = 0.1`, `BAJAJ_MIN_PREDICTOR_DIR_NORM = 0.5`,
     `BAJAJ_MAX_CORRECTOR_DRIFT_STEP_FRAC = 0.75`, `BAJAJ_MIN_ACTUAL_STEP_FRAC = 0.1`,
     `BAJAJ_MAX_STEP_COS_MIN = 0.85` (prevents branch-jumping across narrow necks),
     `BAJAJ_POST_STEP_CLOSE_MIN_TURN_RAD = 1.65π`,
     `BAJAJ_POST_STEP_CLOSE_DIST_FRAC = 0.65`, `BAJAJ_MAX_TOTAL_TURN_RAD = 2.5π`,
     `MIN_REFINED_LOOP_DIAM_DP_MULT = 3.0` (`> 3 d_p` after `d_p` dedup);
     arc/component curve distance `CHORD_SLAB_OVERLAP_FRAC = 0.1`,
     `CHORD_ARC_MAX_CORR_FRAC = 0.5`, `PAIR_COMPONENT_EXCURSION_MULT = 8.0`;
     scale-relative 2D orientation floor `POLY2D_AREA_EPS_MULT = 16.0` (`× ε_mach · scale²`);
     Fig. 11(c) interior cap & dyadic collar `CAP_RAY_NEWTON_MAX_ITERS = 10`,
     `CAP_RAY_EARLY_TAU_FRAC = 0.25`, `CAP_RAY_MIN_COS = 1e-4`,
     `MIN_CAP_AXIS_SEP_TAU_MULT = 2.0`, `MAX_CAP_APEX_FAN_DEGREE = 24`,
     `CAP_RING_BASE_DELTA_MIN = 1e-3`, `CAP_RING_BASE_DELTA_MAX = 0.25`,
     `CAP_RING_MAX_DYADIC_SHIFT = 20`, `CAP_RING_LINEAR_RHO_FLOOR = 0.25`,
     `CAP_RING_MIN_RHO = 0.08`, `CAP_RING_MIN_INNER_RAYS = 8`; local chart CDT
     splice `SPLICE_CAVITY_CLEARANCE_EDGE_FRAC = 0.35` (`0.35 · min_loop_edge`,
     zero absolute floor), `MAX_SPLICE_CAVITY_TRIS = 64`,
     `SPLICE_KEEP_INTERIOR_VERT_EDGE_FRAC = 0.6`, `SPLICE_EXT_COLLAR_STEP_MIN = 0.02`,
     `SPLICE_EXT_COLLAR_STEP_MAX = 1.0`, `MAX_SPLICE_EXT_COLLAR_RINGS = 16`,
     `SPLICE_EXT_COLLAR_OUTER_DIAM_FRAC = 0.75`, `SPLICE_EXT_COLLAR_MIN_RAYS = 8`,
     `SPLICE_EXT_COLLAR_MAX_RAYS = 256`, `SPLICE_EXT_RING_SEP_RAD_FRAC = 0.35`,
     `SPLICE_EXT_RING_SEP_EDGE_FRAC = 0.4`, `SPLICE_EXT_INNER_CLEAR_FRAC = 0.4`,
     `SPLICE_EXT_PEER_CLEAR_FRAC = 0.45`; arrangement chord matching
     `ARRANGEMENT_CHORD_MATCH_WORK_MULT = 2.0` (`2 · TAU_WORK · scale`).
   - `geom.rs:875-882`: 1D conic closest-point polish `CONIC_CLOSEST_NEWTON_ITERS = 8`,
     `CONIC_CLOSEST_MAX_PARAM_STEP = π/4`, `CONIC_CLOSEST_LINE_SEARCH_HALVINGS = 6`.
   - `crates/kernel-v2/src/tessellate/developable.rs:2467-2515` (render-mesh
     graded hole collar retained for `C0116`, without phase stagger):
     `COLLAR_EQUILATERAL_ALTITUDE_RATIO = √3/2`,
     `COLLAR_FINE_HOLE_W_FACET_RATIO = 0.25` (`4 ds_0 < w_facet`),
     `COLLAR_UNIT_SUM_MIN_NORM = 1e-12`,
     `COLLAR_MIN_STEP_HEIGHT_FLOOR_MULT = 4.0`, `COLLAR_DYADIC_RATIO = 2.0`,
     `COLLAR_MAX_DYADIC_RINGS = 24`, `COLLAR_MIN_RING_SAMPLES = 12`,
     `COLLAR_MAX_RING_SAMPLES = 2048`, `COLLAR_ODD_RING_PHASE = 0.5`,
     `COLLAR_OWN_HOLE_CLEAR_OFFSET_FRAC = 0.5`,
     `COLLAR_BOUNDARY_CLEAR_STEP_FRAC = 0.5`,
     `COLLAR_RING_SELF_CLEAR_STEP_FRAC = 0.5`,
     `COLLAR_CAVITY_MIN_SEP_STEP_FRAC = 1/3`,
     `COLLAR_TARGET_CONVERGED_REL_TOL = 16 ε_mach`,
     `COLLAR_BELT_HALF_BAND_W_FACET_MULT = 1.0`,
     `COLLAR_OUTER_ROW_MAX_W_FACET_MULT = 4.0`,
     `COLLAR_OUTER_ROW_SPAN_DIV = 16.0`,
     `COLLAR_EXCLUSION_OVERLAP_W_FACET_FRAC = 0.25`,
     `COLLAR_WALK_MAX_STEPS = 128`, `COLLAR_MAX_CAVITY_TRIS = 64`.

**Amendment (2026-10-28, merge review — two S3 sites returned to named
declines).** The Gemini agent stopped on a quota limit after the commit
above; the merge reviewer finished it. The integration suites showed two of
S3's new failure sites were wrong to add:
1. *Seed left its candidate area* (`stage4_small_loop.rs`, the `d_area`
   postcondition). §4.3.3 (`:524-532` R): meshes within `d_ε` that do not
   cross hold "a tangent point, or a small loop, or no intersection"; a
   solve with no solution in the domain rules out Case IV. A seed that
   converges outside its area found no intersection there (it slid onto the
   large curve on the same face pair, which `:502-505` L removes as
   redundant). As a failure site it sent five cone-section suites
   (`yr17_adversary`, `yr21_cone_ellipse`, `yr22_adversary`,
   `yr22_cone_parabola`, `yr23_adversary`) to `RefinementExhausted`. Now a
   census-logged decline (`small_loop_seed_left_area`).
2. *Seed unsupported by any Stage-3 SSI curve.* Measured: ssi-rs collapses
   a plane 2.1e-8 inside a cylinder (δ = 1e-4·r, below MIN_FEATURE_SIZE)
   into ONE tangent line, while the Newton-exact r0 sits on the true line
   pair 3.02e-6 away. As a failure site it drove the §4.5 loop to adopt an
   output with a vertex 2.13e-8 off its surface (N100 item 9). Now a
   census-logged decline (`small_loop_seed_unsupported_by_ssi`), as at
   base; it must not become a site until N100 item 9 is closed. The ssi-rs
   collapse itself is the MIN_FEATURE_SIZE contract (sub-feature near
   tangency), not a new deviation.
**Amendment (2026-12-30, a silent WRONG ahead of F4: the curve the removals
reduce to one point; spec `specs/yang_43_tangency_newton.md` §6).** The
paper (`refs/text/yang2025_hybrid_boolean.txt:535-548`): "During
optimization, we remove a point if it is too close to another point on the
same loop. For cases where there is only one isolated intersection point in
a potentially intersected region, or after removing all the points too
close to each other, there is only one point left, the point being either a
tangent point or a point on a small loop. Then we compare the normal
vectors of the two surfaces … Otherwise, it … belongs to a loop … we …
use this point as a seed to find the whole loop." The kernel made the
removals — the same-point merge (N55), the removal at the model tolerance
(N56), §4.5.3's out-and-back point (N29) — and never asked what a curve
they left one point of was (matrix `4.3-18` carried it as open).

*The customer* was found by the OCCT parity oracle (kernel 1.0 gate 1.4),
not by an oracle of the project's own: the pair matrix's
`pm_06_cylinder_cone_cut_s1` returned ONE body where the cut leaves two.
The second is a sliver between a cap, its lateral and the cone, 236 mm
long, 2.5 mm deep, 743 mm³ — 1e-5 of the volume, inside every band. The
Stage-1 meshes (cylinder at 12 segments, sagitta 65 mm) hold a 15 mm wedge
of it at one corner. The wedge's two rim crossings both relocate to the
exact triple point at that corner (the other root is 236 mm away), the
same-point merge joins them, and the out-and-back removal takes what is
left. The result was closed, on-surface and had an empty failure set.

*Built* (`stage4_correct/loop_seed.rs`). One vantage point over all the
removals: `pair_curves` lists the curves the mesh holds when the relocation
is done (per face pair, the connected runs of mesh edges with a triangle of
each face), and `lone_point_loops`, called when the last removal is done,
reads which of them the mesh holds no edge of (`reduced_to_a_point`). For
each, `arc_from_lone_point` follows S_A ∩ S_B from where the curve's points
stood, each way along n_A × n_B (predictor–corrector on
`relocate_onto_implicit_pair`), while it stays inside both faces. Parallel
normals (Yang §5's 1e-6 rad) are the paper's tangent point: nothing is
followed. A way that reaches a point the mesh holds on a curve of the same
two faces makes the lone point that curve's own — the paper's "a point is
regarded redundant if it falls in another accurately solved intersection
curve" (`:502-506`). Otherwise an arc inside both faces longer than d_p is
a loop the meshes do not hold, and it is recorded as a `MissedIntersection`
failure on the two faces for §4.5.2 (`boolean::refine_loop`).

*What is still not the paper's* (N91 stays OPEN):
1. The loop is not traced INTO the meshes. The paper traces it (Bajaj) and
   §4.4.1 / Fig. 11(c) puts it into both meshes; here it is a recorded
   failure and the two faces are refined until the meshes hold the loop
   themselves, as T6 does for Case III. The kernel's tracing-and-splice
   (`stage4_small_loop`) takes closed loops interior to both faces, found
   from non-crossing pairs; an arc that ends on a face's edges, as this
   one does, is not one of those.
2. "Inside the face" is read from the face's Stage-1 mesh and its B-Rep
   edges (`FaceDomain`): the point lies over the mesh, no farther off it
   than the mesh is off the surface; at a mesh edge the face ends on, the
   exact divider of that B-Rep edge says where the face ends and the
   triangle only which side it is on (a chord of a curved edge is up to
   its sagitta inside the edge — 65 mm here against a 2.5 mm sliver). The
   paper reads a parameter domain. An edge with no divider (a
   `SurfacePair` edge) is read from the chord. UNSIGNED reading.
3. The arc's threshold is d_p = `TAU_MODEL·(1+scale)` (`:744-745`): two
   points farther apart than "too close" are two points. The paper gives
   no length below which a loop is no loop. UNSIGNED reading.
4. The redundancy rule is applied to the arc inside the two faces, not to
   the whole curve of the two surfaces: the sliver's arc and the cut's
   main curve can be one curve of the cylinder and the cone, leaving the
   lateral through the rim between them.
5. The tangent-point branch does nothing new: a lone point with parallel
   normals stays as it was (this entry's first half).

*Measured* (release; one binary, the test printing each reduced curve to
`YANG_S433_LONE_POINT_LOG`). `pm_06_cylinder_cone_cut_s1`: two bodies,
CORRECT, 27 s; the loop is read at three density rungs before the meshes
hold the sliver, as 0.2360 m on cap × cone and 0.2363 m on lateral × cone
(the sliver's two long edges). Corpus **360C / 0W / 9E / 5EE / 0T**,
`results.json` byte-identical: seven curves are reduced to a point in four
cases. One is a loop — `R0032`, 3.45 units of a curve at a density rung
that already records 20 other failures. One is redundant — `R0050`, a
six-point run beside a curve the mesh holds. Five have no arc inside their
faces (`R0099`, `F0060` ×4: the curve leaves both faces at the point).
The rotation sweep's 1,865 lines are identical to the build before it. The
pair matrix, 3 seeds: 134 CORRECT / 0 WRONG / 1 ERROR of 135, from 135
CORRECT with three of them silently wrong — the same sliver in all three
operations of `pm_06` seed 1 (the OCCT oracle's per-type areas: 543 mm² of
plane, 539 mm² of cylinder and 765 mm² of cone misplaced in each). The cut
returns its two bodies; the union carries the sliver's strip of the lateral
and its piece of the cap; the intersection builds the cone lens between the
two arcs and then stops loud in kernel-v2's render tessellation
(`TessellationFailed`, "patch triangulation folded"): the lens's
lateral × cone edge is a degree-4 curve the mesh holds as eight uneven
points, two pairs of them 3e-5 m apart on chords of 0.09 m.
**`pm_06_cylinder_cone_intersect_s1` is a named loud dip**, taken in place
of a silent wrong. That polyline is the "uneven and sparse" one §4.3.4
refines (`:575-578`), and `refine_intersection_curves` refines periodic
conics only (N7 amendment, matrix `4.3-21`) — but the refinement alone
does not answer it, by measurement. With §4.3.4 applied to every edge that
has no periodic parameter (`subdivide_segment_s434`, one binary, counted first and
then applied; not landed) the pair's degree-4 curves take 18,274 points
(1,023 on one edge), the build goes from 20 s to 93 s, and the intersection
still stops at the same check — on the large cone face now, whose render
patch grows from 18,685 triangles to 295,809. Every point of such a curve
is a B-Rep vertex and every chord a B-Rep edge (matrix `4.4-23`, N94: no
curve is fitted), so a denser polyline is a denser boundary of near
vertices, and the render tessellation splits a boundary chord in 3D and
its neighbour on the surface. The dip is named against **F6's §4.4.2
restoration** — one edge per curve between its junctions — with §4.3.4 for
every curve waiting behind it.

Seed 6: 189 CORRECT / 9 ERROR / 2 TIMEOUT, every case in the category it
had. The contact matrix: 117 CORRECT / 0 WRONG of 255 runs, 19
of 74 cells, the totals of its last report (2026-11-26); eight runs differ
from that report in category, four each way, and the four that left
CORRECT hold no reduced curve — this test does not act in them, and their
move is older than it (`docs/kernel_1_0.md` §5).

Pins: `tests_unit/s433_lone_point.rs` (14: the face reading at a straight
edge, a rim plane, a cap's rim and a plate's hole, against the chords of
their meshes; the arc to the next face edge, under a cap chord, once round
a closed curve, none at a tangent contact or a corner touch; a way that
meets a curve the mesh holds; the curves read from a mesh and which of
them a removal reduced), and the always-on `test-harness`
`assay_pair_matrix::cylinder_cone_cut_seed_1_keeps_its_sliver_body`.

**State: OPEN.**

### N92 — The §4.2.2 Gauss-map overlap filter is not built (matrix M-4)

**Paper.** §4.2.2 (`:440-446`, right column): "conservatively estimate the
Gauss map of the corresponding region on each surface and check if two Gauss
maps overlap" to improve detection accuracy.

**Implementation.** No Gauss-map or normal-cone code in any kernel crate.
`shell_contact.rs:431` `pieces_cross_point` (exact leaf crossing) does the
filtering. D13 (HISTORICAL) calls the filter moot for analytic surfaces;
only its Bézier half (Theorem 4.1) is out of scope under D14 — plane,
cylinder, cone, sphere and torus have closed-form Gauss maps.

**Remediation.** Build it with closed-form maps when §4.2 detection is next
touched; the exact-crossing test is the compensator, so no corpus customer
is known. Matrix 4.2-12, 4.2-13, `s42 F2`. **State: OPEN** (found
2026-10-16).

**Amendment (2026-10-27, roadmap F4): built, measured, PARKED, folded into
N91 by the user.** A closed-form conservative Gauss map for all five
analytic surfaces (`gauss_map.rs`) and its wiring ahead of
`pieces_cross_point` were built on branch `agy/f4-n92-gaussmap` (head
`1519f6ed`, not merged). Measured there: canonical corpus byte-identical
(360C / 0W / 9E / 5EE / 0T); the filter rejected 114 pairs in 8 cases
(F0082, P0045, P0049, R0019, R0025, R0032, R0050, R0085) and every one of
the 608 contacts survived, i.e. each rejected pair was one the exact
crossing test already discards; 1.271 s CPU over the whole corpus. As a
pruner in front of an exact test it changes nothing, and the wiring had to
exempt areas touching a face trim or a mesh crossing (Sederberg's
collinear-normal pair is guaranteed only inside a CLOSED loop; P0021's
rim-clipped lens has normals 61.9° / 51.7° apart), a divergence of its own.
The user's ruling (2026-10-27): park it and fold it into N91. Its real role
in the paper is the admission test for small closed loops that no mesh
crossing reveals (§4.2.2 `:440-446` with §4.3 small-loop tracing
`:598-601`), so it is built with N91 as that test, starting from the parked
branch, and the trim-boundary question is decided there against a real
small-loop customer (C0116's strictly interior contacts).

**Resolution (2026-10-27, roadmap F4 Step 3).** `crates/yang-rs/src/gauss_map.rs`
(`GaussMap::from_uv_rect`, `from_triangle`, `from_triangles`, `overlaps` across
`Plane`, `Cylinder`, `Cone`, `Sphere`, `Torus`) is now live in its §4.2.2
(`:440-446` R, Fig. 10(b) `:489-491` L, §5.6 `:1033-1035` R) role as the
admission test for `< 2d_ε` non-crossing small-loop and tangency candidate
areas (`stage4_small_loop::discover_small_loop_candidate_areas`,
`stage4_tangency::discover_operand_pair_tangent_points_newton`). Decided
against real customer `C0116` (`specs/yang_43_tangency_newton.md` §4.3): by
Sederberg et al. 1989 (`:442-446` R), every strictly interior closed loop
encloses a collinear normal pair `n_A = ±n_B` regardless of whether its
surrounding coarse strip triangles touch the face's outer rims (`C0116` is
admitted unconditionally with zero trim-boundary exemption, while open
trim-clipped arcs like `P0021` remain on `shell_contact::contact_pairs` T6).
Pins: `crates/yang-rs/src/tests_unit/s422_gauss_map.rs`. Matrix rows `4.2-12`,
`4.2-13`, `5.6-02` → `FAITHFUL`; `M-4` resolved.
**State: RESOLVED.**

### N93 — Stage 1 neither computes d(T) nor certifies d_ε (matrix M-6)

**Paper.** §4.1 (`:289-292`, `:354-390`, Appendix A): every triangle's
surface-to-mesh distance is bounded — d_ε(T) = d_ε for an inner triangle,
d(T) for one with boundary samples.

**Implementation.** Stage-1 boundary triangles carry no d(T); chart boundary
chords are only counted; downstream readers use one operand-level budget
(`normals_chord_bounds.rs` `owner_stage1_chord_budget`). The sphere's
half-budget rests on a corpus measurement ("≈ 0.82·d_ε",
`surface_face_tessellators.rs:85-92`); cone charts have no bound (N61 OPEN
for cones). The faithful Theorem-A.1 primitive exists — `stage4_dt.rs:101`
`d_of_t` — and only Stage 4 calls it.

**Remediation.** Cleanup Phase 3 (with N5 / N61). Matrix 4.1-01, 4.1-24,
4.1-26, `s41 F2`. **2026-10-27 (F5 Steps 1–2, `specs/yang_41_deps_from_bbox.md`):**
- *Step 1 census:* across all `3,269,201` curved Stage-1 triangles (`88,329` inner across `277` operands + `3,180,872` boundary across `1,142` operands), `stage4_dt::d_of_t` runs with `0` `DtError`s (`max |eval_uv − pt| = 1.467e-9`). Boundary triangles (`d_ε(T) := d(T)`, `:375-384`) have `max_dt_bdy / d_eps_today_primary` median `10.40×` (`max = 55.41×`). Single-triangle Fig.-6 `d_of_t(T)` exceeds today's face `d_ε` on `277 / 277` (`100 %`) of operands with curved inner triangles (`p50 = 5.336×`, `max = 18.461×`; `226 / 277` vs `d_eps_bbox`) because §4.1.1 certifies inner 4-corner sub-patches via Theorem A.2's planar quadrangle (`ω + d < d_ε`, `:1193-1209`), whereas single-triangle `d_of_t` includes the opposite quad corner (`O(√d_ε)`) and cylinder/torus charts emit unstructured CDT inner triangles (`N5`/`N61`).
- *Step 2 (landed, output-neutral):* `stage1_tessellate_once` (`stage1_tessellate.rs`) now computes and certifies `stage4_dt::d_of_t` on every emitted Stage-1 triangle (`Stage1Tess::tri_dt` → `BRep::tri_dt()`, paired with `BRep::is_stage1_inner_tri`), raising a loud `YangError::MalformedTopology` on any `DtError` or non-finite bound (row `4.1-24` `ORDER` → `FAITHFUL`, row `4.1-26` `MISSING` → `PARTIAL`). Remains **OPEN** for inner `ω + d < d_ε` certification under F5 item 3 (`N5` / `N61`) and §4.2.1 octree consumption (`4.1-27`). **State: OPEN** (found 2026-10-16).

*Amendment 2026-12-30 — the §4.1.1 test exists, unwired.* `param_surface`
gains `quad_bound` (Fig. 3 and Theorem A.2: the corners projected onto the
plane through the four edge midpoints, ω from the control net to the
projected quadrangle, d from it to the two triangles, accepted at
ω + d < d_ε; Fig. 4's fallback to one triangle under Theorem A.1 when the
quadrangle is concave) and `uniform_subdivision_level` (`:316-321`,
`:375-383`: every sub-patch split in four until all pass). Both are
generic over `ParamSurface::bezier_patches`, like `control_net_distance`,
so an instance cannot answer for itself. No production path calls them:
Stage 1's meshes and every hash are unchanged, and no inner triangle is
certified by them yet. Measured in the pins: on a cylinder cell d = 0 and
ω = r(sec h − cos h), twice the chord's sagitta to first order — the
paper's test asks for a denser mesh than a chord bound at the same d_ε.
The plan they are the first step of, and the ten places the paper leaves
to a reading, are `specs/yang_f5b_stage1_one_cdt_per_face.md`. Matrix
`4.1-11`, `4.1-12`, `4.1-13`, `A-03`: MISSING → PARTIAL. State: OPEN.

*Measured the same day* (`YANG_S1_LEVEL_CENSUS`, print-only; spec §5a):
on the corpus's 19,614 curved-face rows no face needs more than three
levels of the four-way split at the paper's d_ε. The grid would hold
1.7 × today's curved triangles in total, and 4,826 rows would get a
coarser mesh than today's — 775 of the 1,690 whole-turn cylinders pass
with four quarter-turn cells, because the paper's d_ε is 1 % of the
model's diagonal whatever the feature's radius (N85).

*The face chart, same day, unwired.* `stage4_patch_chart::face_chart`
charts a face on its surface's parameter domain from its trim loops alone
— which loop is the outer one from the face's `reversed` flag, a band or a
cap from the way the loops wind a period — where the §4.4.1 update reads
the same facts off a patch's triangles (`ChartFacts`). The update's chart
is unchanged in effect (corpus `results.json` byte-identical). Measured
with `YANG_S1_FACE_LOOP_CENSUS` on the corpus's 21,720 curved-face rows: a
boolean's faces carry their trim curves alone and those are the mesh's
boundary in the mesh's direction (20,056 of 20,057), a primitive's face
carries its seam in its loop (1,663), and the loops' chart is the
triangles' chart on all 21,641 disc, azimuth-band and cap rows, each hole
on the period copy its outer loop encloses. Torus tube
bands (70) and whole spheres and tori (9) are refused by name. Since
2026-12-31 the cylinder and cone chart faces are meshed from it (N61,
N125; spec §6 item 2); a disc whose outer loop meets its own copy a period
on is refused (`DomainRefusal::SelfOverlap`).

### N94 — Boundary curves are restored as 3D analytic curves; no parametric-domain (p-)curves (matrix M-7)

**Paper.** §4.4.2 (`:581-594`, right column): "the boundary curves can then
be easily collected and mapped back to the parametric surfaces by fitting
the curve in the parametric domain"; results are "parameter surfaces and
their boundary curves in the parametric domain".

**Implementation.** Stage 6 emits 3D analytic curves (`Circle`, `Ellipse`,
`Hyperbola`, `SurfacePair`, …) and coalesces them in four passes; kernel-v2's
B-Rep carries no p-curves at all.

**Case for keeping (PROPOSED).** Every surface in scope (D14, analytic
primitives) has a closed-form inverse parameterization, so a p-curve is
DERIVABLE from the 3D curve wherever a consumer needs one (kernel-v2's
charts do exactly that); the paper fits p-curves because its NURBS
surfaces have no such inverse. The case stands or falls with D14, itself
DELEGATED. Matrix 4.4.2 rows, `s44 F7`.

**State: PROPOSED** (found 2026-10-16; awaits a prose sign-off request with
D14 — A15.7).

## N95 — cherchi-rs Stage-2 detection and input prep: the reference's complexity, not a quadratic port (matrix M-1 cost, R0044)

**Reference.** Cherchi 2020 `arrangements/code/intersection_classification.cpp:47-94`
`find_intersections`: an octree over the triangle AABBs, and per leaf pair
`t0->intersects_triangle(t1->v, /*ignore_if_valid_complex=*/true)` — cinolib's
`triangle_triangle_intersect_3d` returns `DO_NOT_INTERSECT`,
`SIMPLICIAL_COMPLEX` (coincident, or meeting exactly at a shared vertex /
edge) or `INTERSECT`, and only `INTERSECT` is a pair. Input prep
(`processing.cpp:67-119`, `booleans.cpp:179-313`) dedups vertices and
triangles through hash maps.

**Implementation (until 2026-10-17).** `detect_intersecting_pairs` iterated
every `(i, j)` with an AABB pre-test (the module's own "deviation #20 — no
spatial index … not on critical path for the meshes Yang-rs will
produce"), and reported every non-`Disjoint` pair, so every neighbour of a
closed input mesh was a candidate; each such pair asks `orient3d` of a
shared vertex against the other triangle's plane — exactly 0.0 — and N24's
zero tier re-certifies each zero in rationals. `merge_duplicated_vertices`
and `remove_degenerate_and_duplicated_triangles` interned through linear
scans. Measured on assay R0044 (a 68-triangle cutter against a
100,348-triangle revolved gear; `CHERCHI_TIME_PROBE=1`): 604,277 candidate
pairs of which 824 cross-input, detection 26.7 s of a 39.2 s Stage 2; at the
§4.5.2 ×4 rung (398,716 triangles) detection 104.5 s, vertex merge 4.85 s,
triangle dedup 22.9 s; at ×8 (795,644) Stage 2 was 652.8 s. R0044 was
CORRECT alone in 1194 s CPU and a TIMEOUT in the corpus (2026-10-17, F-2).

**Fix.** The broad phase is the crate's deterministic AABB octree
(`aabb_tree::AabbTree`, the cinolib-octree equivalent that already served
BL2 and the improper-contact census); the reference's shared-sub-simplex
branch is ported as `intersection_detection::shared_simplex_verdict` (vertex
identity = the soup's merged vertex index, which is the reference's
`vec_equals_3d` after `merge_duplicated_vertices`; a coplanar opposite edge
in the shared-vertex branch defers to the full test, so the set reported is
never smaller than the reference's); both interners are hash maps with the
former equality (`f64 ==`: ±0 one key, NaN never merged). Pins:
`tree_broad_phase_matches_brute`, `closed_mesh_alone_reports_no_pairs`,
`shared_simplex_overlaps_are_still_reported`,
`valid_complex_skip_leaves_every_arrangement_identical` (seven fixtures
including cross-input shared faces, edges and corners — the arrangement is
byte-identical with and without the skip; the classifier's own cpp:460
early return already gave such pairs no geometry),
`prep_hash_interners_match_the_linear_ones`; four detection pins that
asserted the full test's neighbour pairs now assert the reference verdict
and keep the full test's answer under `without_valid_complex_skip`. After:
R0044's natural Stage 2 39.2 → 3.0 s (542 candidate pairs, detection
0.22 s), the ×4 rung 161 → 33 s, the ×8 rung 653 → 163 s before the
interners.

**Corpus.** Detection alone: 350C / 0W / 19E / 5EE / 0T over 374 (release,
8 jobs, 900 s; wall 925.0 s) — versus 349C / 1T exactly ONE move, R0044
TIMEOUT → SUPPORTED_CORRECT (664.5 s), zero detail drift. With the
interners: 350C / 0W / 19E / 5EE / 0T (wall 870.3 s, the lowest since the
loop landed — 1111.2 s on 2026-10-16), zero moves and zero drift against
the detection-only run, R0044 469.0 s (triage §"2026-10-17 (Stage-2
complexity)").

**What this is not.** Not §4.5.2 locality (N62 / matrix M-1 stay OPEN): the
loop still recomputes the whole op, and R0044's region still covers every
face of the gear (a planar cap's one-ring is every flank). It removes the
cost that made the whole-op recompute look like the locality gap. The next
cost on the same case is Stage 4's §4.5.3 sweep: one whole-mesh
`compute_phase_a` per removal — 22.0 s of the natural run's Stage 4 at
100k triangles and 62.9 s of 76 s at 396k (`YANG_STAGE_TIME_PROBE=1`,
`[s4-lap]`).

**State: RESOLVED** (2026-10-17).

## N96 — The §4.5 domain certificate read a curved crease as its whole conic, not the edge's arc (P0020, P0005, R0070)

**Paper.** §4.5 (`refs/text/yang2025_hybrid_boolean.txt:656-659`): "we
collect the point pairs that cannot converge to a distance of 0 **within
their domains**". A face's domain is bounded by its boundary curves — the
B-Rep edges, each an arc of its carrier curve between two vertices.

**Implementation (until 2026-10-18).** `boundary_crease_crossed`
(`stage4_boundary_curve.rs`), the T2 trigger, asks whether a relocation step
crossed one of its face's creases: the step must cross the crease's divider
(sign test) and the crossing point must lie on the crease's EXTENT. The
module states the rule ("a crossing counts only where the step meets the
crease itself"), and a `LineSegment` edge was tested on its segment; but a
`Circle` edge was tested on its whole circle (radius / plane offset only)
and an `Ellipse` / `Hyperbola` / `Parabola` edge on `CreaseExtent::Whole` —
"its plane meets its surface in that one curve, so the plane is the
extent". True for the curve, not for the arc. Anchored on P0020
(2026-10-18, `YANG_S45_BOUNDARY_DOMAIN=census` plus a temporary dump): the
second intersect's four fires all named A:0, the CYLINDER lateral of a
circle-boss ∩ 12-tooth-gear body, bounded by 226 short ellipse arcs where
the gear's oblique flank planes cut it. Each fire's step crossed a flank
plane near the far side of that plane's ellipse — 4.4 to 9.5 cm from an arc
0.08 to 1.7 mm long — and every fire of every §4.5.2 rung (eight, on eight
different vertices and arcs) was of that kind. No vertex left A:0. The loop
refined them to the ceiling and, since the loud ceiling (N66 amendment
2026-10-16), STOPped. The §4.5.3 sweep had seen no reversal there (the
fire vertex lay between its two converged neighbours in parameter order).

This retracts two readings recorded 2026-10-16/17: P0020's fires are not
"a vertex gliding along A:0's boundary crease, the §4.5.1 boundary class"
(`specs/yang_452_cp_region.md` §3, triage "C_p region, L1"; A:0 is not a
planar face either), and the kernel-v2 P0025-corner pin's fire was not the
"missing §4.5.1 interior truncation" (matrix M-2) its `#[ignore]` named.

**Fix.** A curved crease carries its arc (`CreaseArc { curve, p0, p1 }`,
`CreaseExtent::Circle { arc }`, `CreaseExtent::Conic { arc }`), `None` for a
closed edge (`start == end`, the whole curve bounds the face). The crossing
must lie on the arc, or within the step's reach (travel + band, the
`Segment` rule's tolerance) of one of its ends. The parameter is
`conic_param` in the frame Stage 1 builds the arc in (a Circle / Ellipse arc
runs counter-clockwise about the normal from `start` to `end`, a Hyperbola
arc is the parameter interval); an unevaluable parameter or a missing
endpoint keeps the whole curve — the loud side. Parabola edges never pass
Stage 1 (`loop_geometry.rs` rejects them). Pins:
`tests_unit/s45_boundary_domain.rs`
`a_curved_crease_is_bounded_by_its_arc` (ellipse arc, closed ellipse, circle
arc; red-verified — with the arc test forced true it fails on the antipodal
crossing); kernel-v2 `s4_ellipse_pair_corner_chain`: the corner pin
un-ignored and passing on the exact geometry, the ceiling pin corrected to
`the_chained_intersect_emits_no_false_boundary_domain_fire`.

**Corpus.** **353C / 0W / 16E / 5EE / 0T over 374** (release, 8 jobs, 900
s; wall 829.8 s) — versus 350C / 0W / 19E exactly THREE moves, P0005,
P0020 and R0070 ERROR → SUPPORTED_CORRECT, zero regressions, zero detail
drift. What the arc bound removed, per case (a temporary print of every
crossing that met the curve but not the arc, all ops and rungs): P0020 4 —
its whole surviving set, the op now needs no refinement; P0005 22 and R0070
245 — false fires the loop could never clear. Those two cases ALSO carry
real in-arc failures (P0005's natural union 3 T2 + 3 T3; R0070's natural
subtract 90 T2 + 21 T3 + 34 T7), which the §4.5.2 loop now clears — R0070
at the first rung, P0005 at the third — as the paper's mechanism intends.
Post-fix inventory (`YANG_S45_BOUNDARY_DOMAIN_LOG`, a second corpus run,
same score, wall 957.2 s): 360 fire lines over 29 cases, from every
Stage-4 run, natural and refined (the log's `rung=` field is the retired
global chord knob, always 1); on a CORRECT row every one is on a run the
loop did not adopt, and the rest are ERROR rows (R0049 3, P0056 6, P0061 4,
P0029 4, P0015 1, F0064 2). Suites: yang-rs
1505 / 0, kernel-v2 866 / 0, `smoke_corpus_boundary_categories` with the
three pins flipped.

**State: RESOLVED** (2026-10-18, found and fixed the same day).

## N97 — The cone ∩ plane relocation slid along the cone generator instead of taking §4.3.2's step (R0049, P0015, P0029)

**Paper.** §4.3.2 (`refs/text/yang2025_hybrid_boolean.txt:493-502`):
linearize both surfaces as tangent planes at the iterate and move the
point to the closest point of their intersection line L_k = P_A ∩ P_B,
iterating.

**Implementation (before).** `stage4_relocate::project_onto_cone_section`
— the relocation of every cone ∩ plane section vertex (ellipse, parabola,
hyperbola) — kept the vertex's cone AZIMUTH and slid along that generator
to the plane: a closed form labelled "Yang §4.3.2" that is not §4.3.2's
step. It moves the point ALONG the section by ≈ (radial residual)·(n·r̂) /
(n·g), unbounded as the generators turn parallel to the plane; its guard
`|n·g| < MIN_FEATURE_SIZE` compared a length constant against a cosine.
Unledgered — the audit rows 4.3-03 / 4.3-09 / 4.5.1-03 filed it under N7,
whose sign-off covers Stage 3's closed-form CURVES, not a Stage-4 point
step.

**Measured (R0049).** A revolve's 0.015-rad cone against a gear-flank facet
(|n·g| ≈ 6e-3): a 1.4e-6 radial residual slid the vertex 1.6e-4 along the
hyperbola, past the {cone, facet, facet} corner 8.4e-6 away; the exact foot
point lies 1.8e-6 off, inside the facet (independent float solve). The
domain certificate fired and §4.4.1 refused the facet patch; refinement
could not help (the slip scales with 1/|n·g|, not with the chord).
P0015 and P0029 STOPped as `RelocationCrossedCarrierVertex` — the same slip
crossing a junction; the step change was the only variable in the run
that converted them.

**Fix.** `project_onto_cone_section` is now `relocate_onto_implicit_pair`
(the min-norm step on unit-normal distance residuals — §4.3.2's closest
point on L_k) on (cone, plane), keeping the loud `OnAxis` refusal and
refusing a converged point on the other nappe. Taken alone it regressed
P0005 (N90's population, exposed — the generator slide had moved those
vertices parallel to vertical creases); it lands together with N90's
truncation and continuation. (2026-10-23: those were failures to repair from
their bounds' midpoint, not continuations — N90's amendment.) Pins: `tests_unit/s432_cone_section_step.rs`
(R0049 geometry; red-verified — the slide moves 120× the residual);
`yr23_cone_hyperbola.rs` oracle 2's volume pin bounded one-sided (the
mock arc's ends are no boundary; the nearest-point step slides them
outward, 4.19e-3 → 5.20e-3).

**Corpus.** 356C / 0W / 13E / 5EE / 0T over 374 (release, 8 jobs, 900 s;
wall 755.5 s) — versus 353C / 16E exactly three moves, R0049, P0015, P0029
ERROR → SUPPORTED_CORRECT, zero regressions, zero detail drift. yang-rs
1511 / 0.

**Open sibling.** `project_onto_ellipse_via_cylinder` keeps the cylinder
azimuth the same way, bounded by an R1/R2/R3 band ladder (in-band keep,
beyond → in-plane nearest, beyond → STOP); §4.3.2's step would retire the
ladder. Not touched here; measured separately.

**State: RESOLVED** (2026-10-22, found and fixed the same day).


---

## Literature check (2026-10-27)

Ten read-only agents walked the compliance matrix, the DELEGATED entries and
cherchi-rs against the papers (`docs/audits/lit_check_2026_10/`,
`docs/audits/delegated_readjudication/`, `docs/audits/cherchi2020_lit_check.md`);
every status change and claim below was then checked against the code by an
independent reviewer, and false claims were removed before merge. Matrix
not-faithful went 100 → 139 (rows graded FAITHFUL that were not); no geometry
changed. Entries:

### N89 item 3 — REOPENED (RE-RESOLVED 2026-10-27)

The 2026-10-24 fix made the conic helpers cover Parabola/Hyperbola, but the
§4.5.3 sweep's CYCLE ADMISSION (`stage4_correct/reversal.rs:109-121`,
`any_intersection`) still listed only Circle/Ellipse, and `any_pair` required
`!curves.contains_key`, so a loop made only of open conics (e.g. a prism with
sides parallel to a cone's axis piercing its lateral face: four hyperbolas)
was never reversal-tested. The 10-24 pin called the helpers directly, not the
sweep. The Parabola/Hyperbola tangent arms at `:1540-1546` were dead for the
same reason.
**Resolution (2026-10-27):** Replaced `any_intersection` + `any_pair` in
`stage4_correct/reversal.rs:107-116` with `any_cross_incidence` (admitting any
cycle containing at least one cross-operand `A × B` edge in Phase-A `incidence`,
uniform across typed and untyped curves without enumerating `Curve` variants),
replaced the `Circle | Ellipse` variant match in `all_conic` (`:126-131`) with
`geom::curve_plane(c).is_some()`, bounded zero-corner cycles on a single
non-periodic conic (`!conic_param_periodic`, `:174-217`, cf.
`stage4_splice::order_along_curve`) by their `[t_min, t_max]` arc extrema while
sweeping interior arc vertices, and removed the `Circle | Ellipse` pre-filter
in `angle_site_tangent` (`:1566-1684`) so the `Parabola` (`:1570`) and
`Hyperbola` (`:1646`) tangent arms are live (with finite-positive parameter
guards). Pinned directly through `sweep_reversed_intersections` (verified red
first) by
`crates/yang-rs/src/tests_unit/i13_junction_overrun.rs::n89_item3_sweep_visits_and_corrects_all_hyperbola_prism_cone_loop`
and `::n89_item3_sweep_visits_and_corrects_all_parabola_lens_loop`. Matrix rows
`4.5.3-08` and `4.5.3-04` remain `PARTIAL` (the remaining `LineSegment`
`incidence.len() != 2` skip and conic parameter-derivative / mixed-cycle
`ParamOrder` substitution are documented on those rows). **State: RESOLVED (2026-10-27).**

### N98 — Stage-0 coplanar scan bounds ellipse arcs by their endpoints

**Paper.** §4.5.5 (`yang2025:718-732`): check coplanar planes BEFORE
discretization. **Code (before fix).** `boolean/coplanar_scan.rs:184-205` grew a
loop's AABB to the full circle for `Curve::Circle` only; kernel-v2 emits ellipses
as minor arcs (`to_yang.rs:395-413`), whose AABB then covered only the arc
endpoints, not the bulge. A coplanar partner lying beside the bulge was not
paired, Stage 0 was skipped for it, and the meshes were not identical — the
failure §4.5.5 exists to prevent. Found by the literature check (matrix
4.5.5-01); independently confirmed by reading.
**Resolution (2026-10-27):** Added `geom::curve_aabb(curve, p0, p1, closed)`
(`crates/yang-rs/src/geom.rs:693`), exhaustive over all six `Curve` variants
(`LineSegment`, `Circle`, `Ellipse`, `Parabola`, `Hyperbola`, `SurfacePair`) with
one unit test per variant in `geom::curve_aabb_tests`, and called it uniformly
for every loop edge in `boolean/coplanar_scan.rs:193-198` without enumerating
curve types in the scan. Pinned directly on Stage 0 by
`crates/yang-rs/src/boolean/coplanar_scan.rs::tests::n98_scan_near_coplanar_pairs_ellipse_arc_bulge_only_partner`
and end-to-end through `boolean_op` (`validate_solid`, 1 genus-0 shell, Euler
`V - E + F = 2`, exact closed-form volume `5π + 0.5·0.65·1.0`) by
`crates/kernel-v2/tests/f6_ellipse_coplanar.rs::n98_coplanar_partner_in_ellipse_arc_bulge_only_is_paired_by_stage0`
(which previously missed `pair=(4,1)` on AABB overlap and failed with
`MissedIntersection×2`). **State: RESOLVED (2026-10-27).**

### N99 — cherchi-rs projection-axis filter decides on raw coordinates

**Reference.** Cherchi 2020 §4.2 / §4.2.1 (`refs/text/mesh_arrangement.txt:266-301`)
picks the 2D projection plane by the dominant component of the triangle normal
`n = (b - a) × (c - a)`. Per Attene 2020 App. A (`refs/text/attene-predicates.txt:579-585`,
*"where b_j is the absolute value of either one of the input variables v_i or a
difference v_a - v_b between two of them"*), Meyer & Pion 2008 FPG
(`refs/text/meyer_pion2008_fpg.txt:161-189, 265-299, 658-705`), and Cherchi 2020
App. A (`mesh_arrangement.txt:1020-1022`), the semi-static error bound on a
cross-product component `(b_u - a_u)(c_v - a_v) - (b_v - a_v)(c_u - a_u)` MUST
scale by `δ = max(|b - a|, |c - a|)` over the six coordinate differences
(whereas §4.2.1's prose summary at `:298-299` misstated `δ` as the max over raw
coordinates, under-bounding opposite-sign edge differences by up to `4×`), with
underflow/overflow protection (`meyer_pion2008_fpg.txt:265-299`).

**Code (before).** `predicates/orientation.rs:71-110` `max_component_filtered`
built `max_var` from raw coordinates `max(|a|, |b|, |c|)`, multiplied by
`4 * f64::EPSILON = 8.881784197001252e-16` (`< 8.88395e-16`), accepted a
single-`eps` margin `az > ax + eps`, and omitted any subnormal/finiteness guard.
On the audit's `TC-1` input (`a = (-0.65625, -0.84375, 0)`,
`b = (0.65625 + 105u, 0.84375 + 135u, 0)`,
`c = (0.65625 + 63u, 0.84375 + 81u, 0.25u)`, `u = 2^-53`), exact
`n = (4.68375e-17, -3.64292e-17, 0)` has `n_z == 0` identically, yet
`max_component_filtered` returned `Some(Axis::Z)` — projecting the triangle via
`triangle_plane` (`arrangements/soup.rs:395-400`, `:901`) onto XY with exact
zero area (amplified by `earcut_linear`'s silent exit at `enforce.rs:711-744`).

**Fix (2026-10-27).** `max_component_filtered` (`crates/cherchi-rs/src/predicates/orientation.rs:139-179`)
now computes `max_diff = max(|b - a|, |c - a|)` over the six edge-difference
components, `eps_n = DELTA_CROSS * (max_diff * max_diff) + SUBNORMAL_GUARD`
where `DELTA_CROSS = 8.886121005691226e-16` (`predicate-gen/src/fpg.rs:69-126`
`Sfe::translation_input()` through `d0*d1 - d2*d3`, `Sfe::delta(2)`) and
`SUBNORMAL_GUARD = 1e-300`, checks finiteness of `max_diff`, `margin`, and
`|n_x|, |n_y|, |n_z|`, and requires the doubled comparison margin
`margin = 2.0 * eps_n` (`ax > ay + margin && ax > az + margin`) so both noisy
components are bounded and any accepted axis provably has `|n_i|_exact > eps_n > 0`.
Uncertain inputs fall back to `max_component_exact` (`dashu::RBig`), and
`max_component_in_triangle_normal` asserts in debug builds (`debug_assert!`)
that the chosen axis has a nonzero exact normal component. Companion hardening
(`UL-04` / `N24`): routed `collinearity.rs`, `point_in_triangle.rs`, and
`simplex_location.rs` through `predicates::orient2d`.

**Pins & verification.** RED-verified before the fix (`target/agy-logs/red.log`:
5 failing pins, `max_component_filtered` returning `Some(Z)` on both `TC-1`
witnesses). Unit pins in `predicates/orientation.rs`:
`n99_tc1_o1_vertical_triangle_never_selects_zero_area_xy_plane`,
`n99_tc1_subnormal_cross_product_matches_exact_axis`,
`n99_overflow_edge_difference_falls_back_to_exact`,
`n99_collinear_triangle_filtered_returns_none`, and
`n99_debug_assert_catches_zero_exact_normal_component`. Suites: `cherchi-rs`
700 passed / 0 failed / 4 ignored; `yang-rs` 1522 passed / 0 failed / 8 ignored.
Corpus: **360C / 0W / 9E / 5EE / 0T over 374**, zero moved cases (contended 8-job
900 s parallel run reported 358C / 0W / 9E / 5EE / 2T in 1520.68 s wall with
`F0067` and `F0072` clipping at 900 s CPU under 24-thread SMT load; booked
`single_case` re-checks passed `F0072: SUPPORTED_CORRECT (867.6s)` and
`F0067: SUPPORTED_CORRECT (1091.2s)`, leaving the exact baseline 9 `ERROR` rows
`F0064`, `C0046`, `C0107`, `C0108`, `C0109`, `C0111`, `C0113`, `P0026`, `R0023`).
**State: RESOLVED** (2026-10-27).

### N100 — possible silent paths found by the literature check

Each is a real code path (reviewer-confirmed); none is yet tied to a case
that produces a wrong result. Each needs a census over the corpus (a
print-only probe) before it is called WRONG; a hit preempts everything.
1. `shell_contact.rs:348` returns on every `d_coarse == 0.0` pair before
   `skip()`: meshes touching at a point (no Stage-2 segment) while the
   surfaces cross record no T6 contact, so §4.5.2 never fires (matrix 4.2-06).
2. `stage3_ssi.rs:1334`: with both endpoints off-surface and one candidate
   curve, the curve is attached on producer provenance alone, with no
   containment test (a Case-IV ghost edge).
3. `kernel-v2/src/recover.rs:254-270`: `None => orig()` ships a curved rim
   as a chord with no signal (A15.5 erosion). **MEASURED 2026-10-29
   (remediation O1):** the harness on-surface oracle's corpus census found
   exactly three CORRECT cases with boundary samples off their surfaces, all
   this path — `LineSegment` chords bounding torus faces (R0050, 6.05e-2 m,
   rel 5.3e-3; R0026, rel 1.4e-3) and cylinder + torus faces (R0015, rel
   5.0e-3). Every other CORRECT case reads ≤ 3.5e-10 of its scale. The three
   are now SUPPORTED_WRONG (band d_p = 1e-7 relative,
   `test-harness/src/assay/on_surface.rs`); still OPEN — the fix is typing
   the rim at emission (`specs/yang_output_curve_typing_migration.md`),
   not a band. **The three measured cases are FIXED at emission
   (2026-10-30, N60 amendment, N104):** their chords were Stage 3's
   untyped perpendicular torus × plane sections (R0015, R0050), bit-twin
   rim circles read as ambiguous (R0015) and Stage-0 overlay A×B chords
   coarser than the chain bound (R0026); all three now type in yang, and
   `try_recover` no longer sees them. The bail itself is still silent for
   any unmeasured path (remediation K6). **Item 3 CLOSED (2026-10-30, K6):
   the path is LOUD.** A production gate after assembly,
   `kernel-v2/src/validate.rs` `validate_boolean_output_chords` (wired in
   `boolean_op` beside the planarity gate), refuses any `LineSegment` edge
   of a curved output face that leaves the face's surface between its
   endpoints (seven interior samples — a line meeting a surface of degree
   ≤ 4 in nine points lies in it; band `TAU_EVAL`·(1 + ‖p‖∞)), typed
   `ChordOffCurvedSurface`. Rulings pass. The gate has the surface context
   the bail lacks, so it covers the bail and any chord a partial re-fuse
   leaves. Corpus neutral (see the 2026-10-30 K6 run in
   `docs/review/remediation_2026-10-28.md`). Pin:
   `kernel-v2/tests/k6_boolean_output_chords.rs`. The `recover` pass itself
   stays an unledgered repair layer (audit §5 finding 2), retired by
   emission typing, not by this gate.
4. `stage5_topology/patches.rs:858` `select_outer_cycle`: sphere, torus and
   other surfaces fall to `by_edges` (most edges wins — a sampling-density
   proxy, the R0070 class), so a holed sphere/torus face can be labelled
   inside-out.
5. `stage4_correct.rs:2583-2590`: a transit is KEPT when the crease side is
   undetermined (`None => Ok(t)`) — a guess where the code should decline.
6. The crease index excludes every `SurfacePair` crease, so T2 cannot see a
   crossing in a chained boolean.
   **MEASURED 2026-11-17 (`YANG_N100_CENSUS`, item 6, release corpus):**
   17 cases carry faces whose `SurfacePair` creases `CreaseIndex::build`
   drops (18,068 drops; R0085 12,328, P0045 2,104). A shadow T2
   (`domain_postcondition::n100_item6_shadow`, print-only) gives each such
   crease the divider a conic gets on a planar face — the crease's other
   surface — and asks whether any relocation step crosses it ON the edge
   (an open arc: within the endpoint span plus the step; a closed loop:
   anywhere on the curve). Zero would-fire. Every sign change seen (3,686,
   all R0085) crosses the curve 0.75–0.84 m from any `SurfacePair` edge of
   its face, where the other surface bounds nothing. No corpus customer;
   the blind spot stays OPEN until F5a's domains replace the crease
   certificate (N107).
7. Hyperbola and SurfacePair chains take d_ε from `ellipse_chord_bound` /
   `surface_pair_chain_bound` and never read `edge_refine`, so §4.5.2
   refinement is a no-op on them (the loop ends loud, `RefinementExhausted`).
8. `CHERCHI_GRAZE_AWARE_RAY`, `CHERCHI_SCE_SHORTCIRCUIT` (and
   `YANG_S1_SELF_CONTACT`/`_CHART`) are release-active switches that change
   output when set; the Cherchi pair is absent from
   `docs/kernel_probe_registry.md`.
9. *(Added 2026-10-28, F4 merge review — MEASURED, not a census guess.)*
   The §4.5.2 loop (`boolean::refine_loop`) adopts a refined output
   without testing its loop vertices against their faces' surfaces. With
   F4's small-loop pass recording a site on a near-tangent cylinder × plane
   (δ = 1e-4·r), the adopted output was Ok with a loop vertex 2.13e-8 off
   its surface (band 1.0e-9):
   `n2_rim_mint_adversary::near_tangency_sweep_valid_or_loud`, SILENT-WRONG.
   That site is declined again (N91 amendment below), so the case is green;
   the adoption hole stays for any other path that records a site there.
   Remediation: the loop's acceptance test checks every emitted loop vertex
   against its face surface (the T4-on-emitted-body rule extended), and
   only then is the site set's emptiness trusted.
   **FIXED 2026-10-28 (T8, `boolean::failures::off_surface_vertex_sites`):**
   every emitted face's loop vertices are read against its surface
   (Euclidean; a cone's radial residual × cos α) within kernel-v2's import
   band `1e-9·(1 + max(size, |p|))`; a vertex beyond it is a §4.5 site
   naming the face's input lineage, so neither the natural body nor a
   refined one is adopted with it. Census (`YANG_OFF_SURFACE_CENSUS`, full
   corpus + yang-rs/kernel-v2 suites): corpus 360C / 0W / 9E / 5EE / 0T,
   zero moved verdicts; R0099's NATURAL body carried a face vertex 7.3e-3
   off its surface on main and was accepted — T8 refines it to an exact
   body, still CORRECT. One crate pin moved Ok → loud:
   `m8_disc_coplanar` disc∩disc crossing SUBTRACT, whose rim-crossing
   vertex is the chord∩chord point 4.4e-3 off its cylinder (the deferred
   exact arc∩arc crossing); refinement shrinks it to 1.25e-4 at ×16 but
   cannot remove it, so it ends LOUD — renamed
   `disc_disc_crossing_subtract_is_loud_until_exact_arc_crossing`. Pins
   `tests_unit/t8_off_surface.rs`.
10. *(Added 2026-11-17, matrix re-audit, row 4.5.2-01 — read in the code.)*
   `stage1_tessellate.rs` passes `face_refine_factor(face_refine, f_idx)` to
   the sphere tessellator but not to `tessellate_cone_face` (nor the closed
   torus and plane interiors), so a §4.5.2 refinement naming a cone face
   does not densify its interior (`:659-661`, "increase the mesh resolution
   of the parametric surfaces associated with the erroneous regions"). Like
   item 7 it ends loud (`RefinementExhausted`), not silent: a capability
   gap of the one loop, answered by F5b (one tessellator over the
   interface). Item 8's two cherchi switches are registered in
   `docs/kernel_probe_registry.md` (2026-11-17).
**Census (2026-10-28, `YANG_N100_CENSUS`, full corpus + yang-rs /
kernel-v2 suites; print-only — corpus byte-identical, 360C / 0W / 9E / 5EE /
0T):**
- Item 1: 1,164,070 zero-distance non-crossing pairs over 90 cases (19,707
  in the suites). Exact touches are ubiquitous (curves pass through mesh
  vertices), so this probe is too coarse to find a missed contact; the
  next census must keep only touches whose EXACT surfaces cross deeper
  than the band (T6's own test). **Narrowed census (2026-10-28):** the probe
  now logs only zero-distance non-crossing pairs the arrangement does NOT
  join (`skip`) whose exact surfaces cross (`pieces_cross_point`, T6's own
  test) — i.e. the contacts T6 would have flagged had the shortcut not
  returned. Full corpus + yang-rs suite: **zero** (corpus byte-identical).
  No missed contact measured; open only in the sense that a corpus is a
  sample — the probe stays for prospector seeds. *2026-11-14:* F0076 moved
  rigidly is a touch-only contact whose surfaces cross, and it is NOT this
  path: with the shortcut bypassed, every one of its zero-distance wall ×
  cylinder pairs reads `pieces_cross_point = None` (the exact pieces do not
  straddle each other; N82 amendment of the same date). It is caught one
  stage later, by T9 (N107).
- Item 2: 140 firings in 5 cases (P0049 82, R0074 48, P0005 4, R0077 4,
  P0045 2), all CORRECT; 2 in the suites. The producer-vouched single
  candidate's endpoints are relocation obligations, and T8 (item 9) now
  refuses any body whose loop vertices miss their surfaces. No wrong
  output measured. Open (topology of the chosen edge is not yet checked).
- Item 4: 43 sphere/torus multi-cycle faces in 16 cases; the most-edges
  rule and the largest-3D-Newell-area rule DISAGREE on TORUS faces only, in
  9 cases (C0065, R0015, R0028, R0038, R0074, R0077, R0085, R0096 …), all
  CORRECT. On a torus band two cycles need not have an "outer" one, and a
  3D Newell area is not a chart area either, so neither rule is the
  paper's; no wrong output measured. Open: the principled rule is the
  chart-domain containment (§4.4.2, restore from the surface's own domain).
- Item 5: **zero** firings anywhere. **RESOLVED 2026-10-28:** the
  undetermined-side transit now DECLINES (`CreaseTransitFailure::
  SideUndetermined`) instead of being kept on a guess — unreached, so no
  result changes.
**State: OPEN** (2026-10-27; item 9 added and fixed 2026-10-28; item 5
resolved 2026-10-28; items 1–4, 6–8 open).

**Amendment 2027-01-01 (item 9, T8; design review 2027-01-01 D4).** A loop
vertex whose distance to its face's surface is not a number is a §4.5 site
on every face it bounds: `off_surface_vertex_sites` read `d > band`, which
is false for NaN, so a non-finite vertex was no site and the body could be
adopted with it. Pin: `t8_off_surface::t8_a_nan_vertex_is_a_site_on_every_face_it_bounds`.
The same review item closes Stage 2's door: `cherchi_rs::mesh_arrangement`
refuses a coordinate array that is not whole triples, a non-finite
coordinate and a triangle index past the vertex array with typed
`ArrangementError`s before any exact conversion, where a non-finite
coordinate was converted to exact zero or panicked depending on which
converter met it first (pin `soup::tests::malformed_input_is_refused_at_the_door`).
No paper mechanism changes: §4.2 takes valid meshes. Corpus 359C / 0W /
10E / 5EE / 0T, no case changing category.

### N101 — cherchi-rs ray perturbation exhausted by symmetric 45° vertex fans (UL-02)

**Paper.** Cherchi et al. 2022 §5.3 (`refs/text/cherchi2022_interactive_robust_mesh_booleans.txt:485-492`):
*"Each time a ray does not intersect a patch triangle at an inner point, we
perturb the coordinates of p∞ by ε (without moving its starting point) until
the crossing happens at a point that is interior to a mesh triangle.
Perturbation of point coordinates is performed using the next floating-point
number representable starting from a given number (using `std::nextafter`). The
perturbed ray is then tested again for intersection, and the operation is
repeated until a valid intersection point is found."*

**What it was.** Both the C++ reference (`perturbX/Y/ZRay`, `booleans.cpp:1016`)
and `cherchi-rs` (`perturb_ray_and_find_inters_tri`,
`crates/cherchi-rs/src/labeling/inside_out.rs`) tried only a fixed table of 8
single-ULP `(±1, ±1)` `nextafter` offsets around `ray.v1`. When an axis-aligned
ray passed through a foreign vertex whose spoke edges projected at exact
multiples of 45° and the two off-axis coordinates of `ray.v1` had equal ULP
(for example `(1.5, 1.5)`), every one of the 8 perturbed rays lay in a spoke
plane (`orient3d == Sign::Zero`), `perturb_ray_and_find_inters_tri` returned
`None`, and `prune_intersections_and_sort_along_ray` treated the crossing as a
tangential graze (`0` hits). An enclosed solid's patch kept the `outside` label
(`[]` instead of `[A]`) silently; `refute_inner_label_by_input_bounds` refutes
false `inside` labels only and cannot catch a dropped `inside` label. Likewise,
when both off-axis coordinates sat at `0.0`, all 8 `(±5e-324, ±5e-324)` steps
again lay at exact multiples of 45°; and when the two off-axis coordinates sat
in disparate `f64` binades (e.g. `0.0` with `ulp = 5e-324` vs `1.5` with
`ulp = 2.22e-16`), per-coordinate `nextafter` steps compressed into a narrow
angular wedge around the coarser-ULP axis (and forced N24's exact-rational
`orient3d` underflow fallback on subnormal products).

**Fix.** `perturb_ray_and_find_inters_tri` implements §5.3's repeat-until-interior
rule with deterministic finite termination (`<= 528` candidate rays, zero
tolerances):
1. Stage 1 tries the exact 8 single-ULP C++ offsets in C++ order first
   (byte-identical selection whenever any of the 8 hits a forward `t > 0`
   triangle).
2. Stage 2 expands `p∞` through primitive coprime `(da, db)` (`gcd(|da|, |db|)
   == 1`) Chebyshev shells `s = 2..=8` via iterated `nextafter` (`168`
   additional non-collinear lattice slopes; `(2, 1)` resolves the 8-spoke
   45° apex immediately on attempt 9).
3. Stage 3 runs equiscaled ULP shells (`u = 2·max(ulp_a, ulp_b)` when
   `ulp_a != ulp_b`, and `u = 2·ulp(c_dir)` when `max(ulp_a, ulp_b) < ulp(c_dir)`)
   so disparate-binade and zero-centered coordinates span S¹ in normal floats.
4. Safety net: `prune_intersections_and_sort_along_ray` checks exact
   ahead-of-ray-start (`t > 0`, matching `sort_hits_along_ray` and N20) and, if
   bounded `f64` perturbation still returns `None`, certifies via exact
   `orient2d` whether the vertex ring (`ring_covers_full_disk`) or edge pair
   (`edge_covers_full_disk`) covers the full 2D disk around the ray. A forward
   full-disk event is topologically a crossing and is never dropped as a graze:
   `PruneOutcome::UnresolvedFullDiskCrossing` routes the patch to the existing
   exact `rational_ray_inner_label` path.

**Pins (`crates/cherchi-rs/src/labeling/inside_out.rs::tests`).**
`ul02_eight_spoke_apex_keeps_inside_label` (reviewer reproduction — verified
RED on unmodified `HEAD` `a2058a01`: `left: []`, `right: [InputId(0)]`),
`ul02_mixed_binade_and_zero_centered_apexes_keep_inside_label`, and
`ul02_unresolved_full_disk_crossing_routes_to_rational_ray` (closed 176-spoke
bipyramid realizing every coprime `(da, db)` direction in `1..=8`). Corpus:
`360C / 0W / 9E / 5EE / 0T` over 374 (`0` moved cases).
**State: RESOLVED** (2026-10-27).

### N102 — cherchi-rs generated-ray branch omitted the N69 foreign-graze check (UL-06)

**Paper / reference.** Cherchi et al. 2022 §5.1–§5.3
(`refs/text/cherchi2022_interactive_robust_mesh_booleans.txt:434-459, 470, 481`),
`findRayEndpoints` (`booleans.cpp:525-578`), and deviation **N69**.

**What it was.** Deviation N69 added `ray_grazes_foreign_input` (exact
`orient3d(tri, v0) == Zero && orient3d(tri, v1) == Zero` coplanarity check
against foreign candidate triangles) to the explicit-vertex ray ladder in
`find_ray_endpoints`, but the generated-ray branch (used when every patch
vertex is implicit or on the patch border, such as through-cut hole discs and
bands) returned the first triangle whose synthetic ray passed exact
`seed_tri` straddle/interior validation without checking
`ray_grazes_foreign_input`. On symmetric axis-aligned CAD arrangements where a
generated centroid ray lay in a third solid's face plane (and every patch
vertex was `VertexCoords::Lpi`, outside `refute_inner_label_by_input_bounds`'s
explicit-vertex scope), a grazing generated ray could still be accepted.

**Fix.** In `find_ray_endpoints`'s generated-ray loop
(`crates/cherchi-rs/src/labeling/inside_out.rs`), each validated candidate
generated ray now runs `ray_grazes_foreign_input` when `graze_aware` is active:
if it grazes a foreign input, the loop advances to the next patch triangle, and
if every patch triangle's generated ray grazes (or fails validation), it
returns `Err(InsideOutError::NoExplicitRayOrigin)` so `compute_inside_out_with`
routes the patch to `rational_ray_inner_label`.

**Pins (`crates/cherchi-rs/src/labeling/inside_out.rs::tests`).**
`ul06_generated_ray_grazing_foreign_face_advances_to_next_tri` and
`ul06_all_generated_rays_grazing_falls_through_to_rational_ray`. Corpus:
`360C / 0W / 9E / 5EE / 0T` over 374 (`0` moved cases).
**State: RESOLVED** (2026-10-27).

### N103 — Extension of §4.5.5 to a coincident surface pair the paper does not name: coincident cylinders (`stage0/cylinder.rs`)

**Paper.** §4.5.5 *"Coplanar Surfaces"* (`refs/text/yang2025_hybrid_boolean.txt:718-732`,
Fig. 16 `:752-760`), §5 tolerances (`:743-745`), and §5.5 (`:956-966, :1027-1033`).
Every statement in §4.5.5 names coplanar **planes** only (*"check coplanar
planes and perform 2D Boolean operations before mesh discretizations"*,
*"trimmed common planar surface"*). Its stated reason — *"our discretization
method does not maintain coplanarity in triangle meshes because of
floating-point error"* (`:719-721`) — applies equally (and geometrically at
chord-sagitta scale $s = r(1 - \cos(\pi/N)) \le d_\varepsilon$, not merely
ULP rounding) to two `Surface::Cylinder` faces sharing the same analytic
cylinder: independent Stage-1 prism segment counts $N$, shifted seam azimuths,
non-conformal axial spans, or opposite rim-circle normals ($\pm\hat{a}$) cause
the two inscribed $N$-gon prisms to cross or fail to share overlap triangles
(sidecar-discriminated in `crates/cherchi-rs/tests/task28_plug_in_bore.rs` as
non-watertight on both `cherchi-rs` and upstream C++ Cherchi). However, the
paper does not name coincident curved surfaces.

**Where.** Spec & full step-by-step audit: `specs/yang_455_cosurface_cylinder.md`.
- `crates/yang-rs/src/stage0/cylinder.rs`: `project_extent_to_axis` (`:50`),
  `detect_coincident_cylinder_pairs` (`:66`),
  `detect_coincident_cylinder_groups` (`:289`), `coincident_cylinder_stage0`
  (`:496`), `cluster_rim_rings` (`:783`), `ring_point_sets_identical` (`:982`),
  `rebuild_cluster_with_rings` (`:1011`), `build_conformal_outer_mesh`
  (`:1098`), `band_strip` (`:1187`), and N4 provenance helpers
  (`smallest_covering_arc`, `arc_contains`, `cluster_face_arcs`;
  `specs/n4_coincident_cylinder_provenance.md`).
- `crates/yang-rs/src/boolean.rs`: `:1206-1209` (`coincident_cylinder_stage0`
  dispatched only when planar `stage0_preprocess` returns `None`), `:1220`
  (`detect_coincident_cylinder_pairs` unconditional scan), `:2072-2144` (PR-6
  post-arrangement `TAU_WORK * (1 + max_coord)` vertex weld on `PairCylinder`),
  `:2339-2362` (PR-5 multi-label cylinder membrane keep/drop).
- `crates/yang-rs/src/boolean/predicates.rs:136-195` (`centroid_on_cylinder`,
  `cylinders_are_coincident`), `crates/yang-rs/src/stage3_ssi.rs:1037-1056`
  (SSI skip on coincident cylinders), `crates/yang-rs/src/stage4_correct.rs:744-808`
  (`SurfKey` cylinder arm in `merge_same_plane_patches`; N111), and
  `crates/yang-rs/src/shell_contact.rs:297-313` (identical-`Surface` skip,
  matrix `4.2-11`).

**Comparison against §4.5.5's five steps and planar Stage 0 (`specs/yang_455_cosurface_cylinder.md` §3–§4).**
1. *Pre-discretization detection:* Runs before Stage 2 (probing Stage 1 twice
   at shared $N = \max(N_A, N_B)$), but is preempted whenever planar
   `stage0_preprocess` returns `Some(_)`. Uses `band = max(TAU_MODEL, scale·TAU_WORK)`
   without planar Stage 0's `weld_coplanar_planes` (**N79**), without `#178`'s
   loud `SubResolutionCoplanarGap` STOP on `(band/100, band]` (**N57**), without
   an intra-solid near-coincident STOP, and with unscaled `‖ad_a × ad_b‖ <= band`
   instead of `sin * extent <= band`.
2. *2D $(u, v)$ overlay with periodic seam:* No general $(r\theta, z)$ 2D
   overlay exists (contrast planar `RBig` `coplanar_overlay.rs`). Admission is
   restricted to `groups.len() == 1`, `opposite == true` (cavity bore vs. solid
   wall), full-$2\pi$ 2-ring walls on both operands, and 1D axial containment
   within `band`; periodic $2\pi$ wrap-around is handled by sorting ring
   vertices by `atan2(y, x).rem_euclid(2π)` and wrapping `smallest_covering_arc`
   past $2\pi$. Out-of-scope cylinder pairs silently return `Ok(None)` rather
   than planar Stage 0's loud `CoplanarFacesUnsupported` (**N17**).
3. *Three-way segmentation:* Collapses under full-$\theta$ axial containment to
   1D $z$-bands ($\text{cont-only} = \emptyset$, $\text{Overlap} = [\text{ov\_lo}, \text{ov\_hi}]$,
   $\text{outer-only}$ = flanking $z$-bands outside `band`), using float `band`
   rather than exact rational `RBig` and `zband = 1e-9 * max(|z|, 1)` ring
   bucketing.
4. *Common surface & identical overlap meshes:* Forces shared rim $N$ (with
   one convergent pass across mixed 1-circle × $k$-arc clusters where
   `stage1_tessellate.rs:792` rounds arc counts via `ceil(sweep * N / 2π)`),
   appends literal `Point3` copies of interior `cont_rings` into `outer_mesh`,
   pairs columns within `tol = 0.25 * (2π / N)`, and attributes arc-patch
   provenance (**N4**). **Audit-discovered defects — RESOLVED 2026-10-27 in
   the companion F6 commit** (pinned by `stage0/cylinder.rs::cylinder_pair_tests`
   and `crates/kernel-v2/tests/f6_coincident_cylinder.rs`, verified RED → GREEN):
   (a) axial extents were computed in each face's *local* `(axis_point, axis_dir)`
   frame without projecting onto the shared axis frame, falsely matching
   disjoint extruded cylinders and falsely rejecting contained revolved /
   opposite-axis cylinders — fixed via `project_extent_to_axis` across
   `cluster_cylinder_faces`, `detect_coincident_cylinder_pairs`, and
   `detect_coincident_cylinder_groups`; (b) `outer_mesh` rebuilt the overlap
   strip via `band_strip` while `cont_mesh` kept `cont_tess.tris` verbatim,
   leaving skew crossed quad diagonals whenever `cont`'s top rim circle normal
   opposed `g.axis_dir` (every revolved bore washer and mixed-arc bore) —
   fixed by rebuilding **both** `outer_mesh` and `cont_mesh` through the shared
   `rebuild_cluster_with_rings` (`band_strip` in `(g.axis_point, g.axis_dir)`);
   and (c) flush boundary rings (`r.z <= z_lo + band` or `r.z >= z_hi - band`)
   skipped `band_strip` without verifying identical ring vertex coordinates —
   fixed by checking exact `f64 ==` coordinate-set equality
   (`ring_point_sets_identical`, zero tolerance band) and always routing both
   clusters through `band_strip`.
5. *Overlap boundaries as intersection curves:* Identical overlap triangles
   pocket-dedup in `cherchi-rs` into multi-label sheets; PR-6 fuses sub-`TAU_WORK`
   rim twins; `boolean.rs:2339` drops or keeps the sheet by `(BoolOp, opposite)`
   within `max(d_ε(a), d_ε(b), band)` (centroid distance only, no `la.source`
   face-pair check); dropped-membrane borders resolve in Stage 3 as exact
   `Cylinder × Plane` `Curve::Circle`s, while kept-membrane `Cylinder × Cylinder`
   chords skip `ssi_rs` (`stage3_ssi.rs:1037`).

**Measured customers** (`YANG_CYL_STAGE0_CENSUS=<file>`, registered in
`docs/kernel_probe_registry.md`):
- **374-case categorized release corpus** (`360C / 0W / 9E / 5EE / 0T`, wall
  `975.1s`): **`0 / 374` cases** reach `coincident_cylinder_stage0` (`STAGE0_HANDLED`
  or `STAGE0_NONE` with `groups.len() >= 1`). `detect_coincident_cylinder_pairs`
  fires on **`2 / 374` cases (`C0044`, `C0048`)**, both cap-to-cap flush
  cylinder stacks with zero 2D cylindrical overlap preempted by planar Stage 0.
- **Crate & `.waffle` test suites** (`yang-rs` `1522 / 0`, `kernel-v2` `872 / 0`,
  `gear_flange_union`, `user_case_probe`): `STAGE0_HANDLED` fires on **2 real
  solid booleans** (`test-harness::gear_flange_union::gear_flange_union_builds_full_height`
  on `err.waffle` and `yang-rs::m8cyl_plug_in_bore::plug_in_bore_union_is_watertight`)
  plus **2 lateral-only unit tests** in `stage0/cylinder.rs`; `STAGE0_NONE`
  fires on **2 `kernel-v2::kv13_provenance` tests** (`not_opposite`,
  `multi_group`); `DETECT_PAIRS` alone fires on **6 additional tests** (2 unit
  tests + 4 cap-to-cap stack tests).

**Decision (user, 2026-10-27).** Put to the user: §4.5.5's own stated reason
(discretization does not keep coincident surfaces coincident, `:719-721`)
applies to coincident cylinders more strongly than to planes — two inscribed
N-gon prisms cross at sagitta scale, and §4.5.2 refinement only makes finer
prisms, never one shared mesh — and §5 claims the method works regardless of
surface type; but today's implementation is narrow (single full-2π,
opposite-sense, axially-contained group) and band-assisted. Recommendation
put: accept the extension in principle, do NOT sign the current form
PERMANENT, unify it with planar Stage 0. The user answered, verbatim: *"sure,
unify the cylinder work like you suggested, low priority."*

**Remediation (roadmap F6, low priority):** dispatch alongside planar
`stage0_preprocess` instead of behind it; weld near-coincident cylinder
parameters before Stage 1 with #178's `(band/100, band]` refusal, retiring
PR-6's post-arrangement `TAU_WORK` weld and the `zband = 1e-9` bucketing;
replace the 1D axial-containment special case with a 2D (rθ, z) overlay.

**State: OPEN** (2026-10-27; the extension is accepted in principle, the
band-assisted implementation is the debt).

### N104 — Stage 3 leaves two kinds of A×B intersection edge untyped; their type is restored at emission

**Paper.** §4.3 computes the intersection curves of the two models' surfaces
and refines the mesh onto them; §4.4.2 restores the output's boundaries as
"either the original boundary curves or the intersection curves"
(`refs/text/yang2025_hybrid_boolean.txt:589-592`). Every A×B edge carries
its intersection curve from Stage 3 on.

**What the code does.** `stage3_ssi::build_intersection_curves` types an
edge only when its two incidence entries come from different inputs, and
two A×B families fall outside that:
1. **The perpendicular torus × plane section** (`torus_plane_is_perpendicular_section`,
   ssi-rs T1: circles) is skipped on purpose (M5 torus arm increment 3,
   "recorded, not chased: a typed `Circle` there would enter the conic maps
   AND the torus block"). Stage 4's torus block still relocates its vertices
   onto the exact curve through the implicit-pair Newton, so the GEOMETRY
   is the paper's; only the edge type is missing.
2. **An A×B curve on a Stage-0 overlay face.** The overlay attributes a
   shared coplanar face to one input, so a torus (A) crossing the box's
   bottom face (B, coplanar with A's cap) reads as two A faces, and the
   same-input skip leaves it untyped (R0026).
Both reached the output as `LineSegment` chords and, where kernel-v2's
`try_recover` could not re-fuse them, shipped straight (N100 item 3: R0015,
R0026, R0050, 1.4e-3 – 5.3e-3 of scale off the torus or cylinder).

**Since 2026-10-30** the Stage-5 output-typing pass (N60 amendment) types
both from the two owner surfaces after Stage 4. The output is the paper's;
the debt is that Stage 3 and Stage 4 still carry these edges untyped, so
nothing between Stage 3 and Stage 5 can consult their curve (the §4.3
relocation of family 1 runs through the torus block's own pair Newton, not
the curve map; family 2's vertices are relocated as same-input boundary).

**Remediation.** Type both at Stage 3: the perpendicular section as its
circle once the torus block reads a typed circle (the reason it was
skipped), and the overlay face's A×B curve by reading the overlay's
per-region provenance (N25, roadmap F6) instead of the face attribution.
Then the Stage-5 surface-pair candidates of the N60 amendment become a
validation that finds nothing to type.

**State: OPEN** (2026-10-30).

### N105 — Class-(b) straight operand-edge subdivision vertex elision in `stage4_chain_decimate::decimate_patch_chains_441`

**Paper.** §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:527-536`) rules out
out-of-domain intersection solutions during optimization before §4.4.1 trims
`(M_A, M_B)`, and §4.4.2 (`:586-598`) restores original boundary curves by
bijection from the parametric surfaces rather than reading every mesh-edge
subdivision vertex along an untouched straight operand edge as a B-Rep corner.
Neither §4.3.4 (`:575-593`) nor §4.4.1 (`:546-572`) defines a collinearity
decimation pass on straight operand boundary edges.

**What the code does.** In `crates/yang-rs/src/stage4_chain_decimate.rs::decimate_patch_chains_441`
(called at `stage5_topology.rs:1035` before `emit_topology`; re-sited
2026-10-28/30 from deleted `stage5_chain_decimate.rs`), non-intersection
patch-boundary `LineSegment` runs (`RunKey::Line`, no `intersection_curves`
entry on the undirected edge) undergo forward endpoint subdivision under a
stricter working-precision collinearity rule (`TAU_WORK * (1.0 + scale)` line
distance across every interior vertex `k ∈ (i, j)` and chord length
`l = |p_a - p_b| < d_p * 10³`), preserving surviving authored operand
`BRepVertex` positions (`preserve_verts` at `TAU_WORK * (1.0 + scale)`).

**Customer.** `R0085` Op 2 (`docs/yang_deviations.md` N58 2026-09-22 addendum):
ruled-out grazing mesh crossings split a gear cap∩flank straight operand edge
into sub-`d_ε` segments (`2e-5 … 1e-4`), which `emit_topology` otherwise emits
as 1:1 B-Rep vertices and `LineSegment` half-edges.

**Remediation.** Retires when §4.3.3 Case-IV rule-out runs before §4.4.1
trimming (`N68`, `N80` I2, `N81`) and §4.4.2 output restoration (`N60`, `N94`)
restores surviving straight operand edges by identity from their input B-Rep
edge rather than 1:1 from mesh boundary segments.

**Pins.** `crates/yang-rs/src/tests_unit/s434_chain_decimate.rs::collinear_operand_subdivision_run_decimates`
and `::operand_corner_within_434_band_is_not_elided` (matrix `4.4-23`, `4.4-28`).

**State: OPEN** (ledgered 2026-10-30 from reviewer audit item 8).


### N106 — the §4.4.1 update refuses a CDT on d(T); the paper re-bounds the triangle instead

**Amendment (2026-11-29).** The third local arm of 2026-11-24 below
(`rebuild_patch_folds`) is DELETED: it rebuilt nothing on the corpus, the
rotation sweep or seed 6 once the beyond-corner collapse was gone (N112,
N2). Two local arms stand in for a refused whole-patch CDT:
`local_fig11a_patch_plans` and the chain-fold fan arm.

**Amendment (2026-11-24).** A third local arm now stands in for a refused
whole-patch CDT, beside `local_fig11a_patch_plans` and the chain-fold fan
arm: `rebuild_patch_folds` (N2) replaces the lapping triangles of a refused
patch from their own boundary. It applies no d(T) budget (the triangles it
replaces are no discretization), and carries each new triangle's
recalculated d(T) — the paper's form, on that part alone. Its measured
customer is P0020's cylinder patch (580 triangles, whole-patch CDT at
3.8e-2 against a budget of 1.9e-3). All three arms retire with the refusal.

**Paper.** §4.1.2 (`refs/text/yang2025_hybrid_boolean.txt:357-378`) defines
d(T) for a triangle containing boundary sampling points — the control-net
distance of the covering-rectangle sub-patch (Fig. 6) — and REDEFINES the
error bound per triangle: d_ε(T) = d_ε for an inner triangle, d(T)
otherwise. §4.4.1 ends: "For the newly generated boundary triangles around
the intersection curve, we recalculate d(T) to maintain controllable error"
(`:566-571`). Nothing in either section rejects a triangulation for its
d(T); the boundary triangle carries its own bound.

**What the code does.** `rebuild_patch_planar_bounded_ex`
(`stage4_construct.rs`, the I2d gate) accepts a curved rebuild only if every
new triangle's certified d(T) ≤ min(old max d(T), d_ε) (the 2026-10-16
budget, spec `yang_441_phase2b_patch_update.md` §9 item 3), retries with a
deterministic seed grid (I2e), and otherwise refuses `ChordDegradation`; the
patch then keeps its relocated triangles. Per-triangle d(T) exists at Stage 1
(`BRep::tri_dt`, N93) but nothing in Stage 4 carries or consumes it, so the
"recalculate" has no consumer.

**Measured (2026-10-31).** Of the 24 patches F2 Step 2's retired arms used
to resolve, 11 were this refusal (cylinder and cone patches in R0072, R0059,
R0026, R0070, R0063, P0055, P0041, P0005), each 5–11× over d_ε after the
seed grid. A trial (`specs/n106_refine_to_budget_trial.patch`, a diff against F2 Step 2 as first committed — it also carries the temporary census probes; not landed) that
REFINED to the budget instead — insert each over-budget triangle's chart
centroid and re-CDT — needed two more pieces to terminate: Delaunay in the
isometric chart (r·θ, y) (the (θ, y) chart builds circumferential slivers,
and Fig. 6's covering rectangle charges a diagonal sliver its full width),
and a budget floor at the patch's own fixed boundary chords (a long diagonal
cycle chord certifies 2× d_ε by itself). It converted all 11 and held the
corpus, but broke four suite pins (yr13 cavity-wall triangle classifier,
yr14 cavity sense, cylinder-box backend parity, corner-in-band volume)
because every previously refused patch was rebuilt with seed vertices — and
refinement is not the paper's operation either.

**Remediation.** The paper's form: accept the patch CDT, compute d(T) for
each new boundary triangle, and carry it as that triangle's bound into the
consumers that read d_ε (the §4.2 / §4.5 distance tests). Prerequisites: a
per-triangle bound that survives Stage-4 mutation (N93's `tri_dt` is
Stage-1 only), and an audit of which Stage-4/5 decisions read d_ε. The
2026-10-16 volume regressions that motivated the budget (a band of secant
triangles shaving 7 %) must be re-measured with the isometric chart before
the gate goes — they may have been the anisotropic chart's slivers.

**Progress (2026-11-03, groundwork landed GATED OFF — still OPEN).** Built by
Antigravity (branch `agy/n106-dt-bound`), independently reviewed, sent back
once, landed by the F2 owner:
- **Consumer inventory** `docs/agy/n106_dt_consumers.md`: every Stage-4/5
  site that reads d_ε or refuses on d(T) — including the two live refusals
  the first draft missed (`refill_fan_hole` in the Stage-5 rehome,
  `transit_emission_write`'s `CertificateFailed{"chord"}`).
- **Per-triangle bound** carried in lockstep through every Stage-4/5 mesh
  mutator (`brep.rs`), hard-asserted in release. Owner rule (§4.1.2's d_ε
  for an inner triangle rests on Stage 1's structured sampling): d_ε ONLY on
  a surviving unsplit Stage-1 inner triangle; every Stage-2 split and every
  triangle created in Stage 4/5 carries its own `d_of_t`; NaN when unknown,
  never 0.0. Nothing reads it yet.
- **Isometric-chart patch CDT** (`ChartMetric::Isometric`, cylinder (r·θ, y),
  cone developed sector), behind the production `Parametric` default: on its
  pins 46 → 0 circumferential slivers.
- **Result-neutral, measured:** all 374 corpus cases' canonical geometry and
  error hashes identical to the branch base (`WAFFLE_GEOMETRY_HASH_OUT`, 371
  distinct hashes); F0067 204.0 s → 203.3 s.
Next (F2 owner): wire the bound into the inventoried consumers, switch the
patch CDT to the isometric chart, then retire the I2d refusal and the arms
kept behind it (re-measuring the 2026-10-16 volume regressions first).

**Increment 1 (2026-11-03): the patch CDT runs in the isometric chart.** Every
production patch rebuild goes through `rebuild_patch_planar_bounded_ex`, which
now passes `ChartMetric::Isometric`: Delaunay in (r·θ, y) on cylinders and the
developed sector on cones, boundaries, constraints, lifting and the d(T)
certificate unchanged. Corpus 360C / 0W / 9E / 5EE / 0T held (sequoia, wall
770 s against 757 s); exactly 12 cases changed geometry (canonical hash, every
other case bit-identical) and none changed category: P0014 P0017 P0029 P0039
P0049 R0003 R0004 R0019 R0032 R0044 R0053 R0081. The I2d refusal is still in
force — increment 2 wires the per-triangle bound into the post-update readers
(the inventory's B4/B5, A-rows), increment 3 retires I2d / I2e.

**Reproducibility, corrected (2026-11-04).** An earlier note here called the
trial's failures unreproduced; that was wrong. F0058 fails under the trial in
BOTH sequoia checkouts and at both trial commits (`c079ee36`, `afcfeb48`):
4 / 4 in the main checkout, and in the separate `waffle-iron-trial` worktree
with `RAYON_NUM_THREADS` 1, 4 and default — the same error each time, so the
anchoring below stands. The anomaly is a window of about an hour (2026-11-04,
~02:00–03:00 UTC) in which every run in the trial worktree read CORRECT —
F0058 five times running and a full corpus with only the baseline ERRORs —
with no source change on either side of it. **Explained (2026-11-04): a
build-cache collision, not kernel nondeterminism.** sequoia's
`~/.cargo/config.toml` sets one absolute `build-dir` for every workspace, and
cargo's unit hash for a workspace member is path-independent, so the main
checkout and `waffle-iron-trial` build the SAME intermediate artifacts
(`assay_kv2-<hash>`, `yang_rs-<hash>`); freshness is by mtime, so a checkout
whose sources are older than the other's last build reuses that build.
Reproduced in two throwaway workspaces with a shared build dir: checkout B
printed checkout A's string. With `build-dir = ".../{workspace-path-hash}"`
each prints its own. So in that hour the trial worktree ran main's I2d-on
binary. Gate 4's determinism is unaffected; a second checkout on sequoia
needs its own `CARGO_BUILD_BUILD_DIR` (or the template).

**Measured (2026-11-03): what the I2d refusal still holds up.** Trial branch
with the A1 refusal off (every curved patch CDT accepted, I2e never fires),
corpus on sequoia: still **0 WRONG**; 135 cases change geometry; **8 CORRECT →
ERROR**, in three classes — the work list for increment 2, by measurement
rather than by the inventory:
1. Stage-3 SSI edge matching `AmbiguousCurve { candidates: 2, matched: 0 }`:
   F0058, R0046, R0063.
2. §4.5.2 exhausted on `IllegalIntersection`: C0052, C0054, P0057.
3. `reassembled output would be non-2-manifold`: C0103, F0060.
None is attributed yet; each is anchored before a fix.

**F0058 anchored (2026-11-03).** On main all four intersecting patches are I2d
refusals (`YANG_441_UPDATE_CENSUS=<file>`: `{"ChordDegradation": 4}`,
`APPLIED patches=0`, no Fig. 11(a) arm): the case reads CORRECT on the
RELOCATED mesh, the §4.4.1 update never touching it. With the refusal off the
four patches re-triangulate and the Stage-3 curve build that runs inside the
update (`compute_phase_a_with_side_labels`) meets an intersection edge running
from one Steinmetz ellipse to the other across their crossing (`edge (37,58)`:
`p_s` on one branch, `p_e` on the other, `matched=0`); every refined rerun
then stops on an edge at the crossing that both ellipses contain. Not chain
decimation (`YANG_434_DECIMATE_PROBE` silent: it never runs here) and not a
tolerance. **Anchored (same day, trial probes), first reading RETRACTED:** NOT
a self-touching cycle (every patch cycle entering the update is simple; the
crossings are ordinary cycle vertices). A first probe saw the A patch and the
B patch each add an interior chord (37,58) and I read that as coincident
chords mistaken for a curve edge — **wrong**: an interior chord has two patch
triangles and is not on its patch's boundary. Measured at the failing Stage-3
call itself (same mesh state): edge (37,58) has exactly two mesh triangles, one
in operand A's patch (face 2) and one in operand B's patch (face 2), and it is
on BOTH patches' boundary cycles — a genuine A|B seam, running between the two
Steinmetz branches past the crossing. R0063 shows the identical signature
((69,77): one A triangle, one B triangle, on both cycles) on every refined
rerun. **Mechanism (bisected over the Stage-4 passes, same day):** the CDT
drops no cycle vertex; after the update, A's and B's patch CDTs each close the
corner at the tangent crossing with the SAME ear triangle (previous curve
vertex, crossing, next curve vertex — the two operands' patches are bounded by
the same two curve segments there, and the cylinders are tangent at the
crossing), opposite winding. `remove_doubled_membranes` (N41, a cleanup-§2
repair pass) cancels that pair as a fin: F0058's natural run 228 → 180
triangles, every triangle at both crossings removed (`(45, 4) → (45, 0)`), the
crossings orphaned, and the A|B seam (37,58) left joining the two branches;
each refined rerun likewise (348 → 316). Under I2d both CDTs are refused, so no
ear is ever made. **Owner:** the tangent crossing is not an ordinary cycle
corner — §4.3 tangency (F4) / the update's corner handling, not the membrane
pass, which only exposes it; recorded as a customer of both, no fix yet.
R0046 differs and is not yet anchored.

**Re-measured on main (2026-11-04, `trial-no-i2d-2` = e75b632b + the A1
refusal off, private build dir):** corpus 352C / 0W / 17E / 5EE / 0T, wall
767 s; the eight CORRECT → ERROR cases are exactly the 2026-11-03 eight, so
75f2f1be (Stage-3 pair-curve membership) moved none of them.

**R0046 anchored (same day, trial probes with `TRIAL_PTS` at the failing
edge's endpoints): F0058's chain, plus the pinch split.** The plane is
parallel to the cylinder axis (normal·axis ≈ 0), so the exact section is two
generator lines; the failing edge (26,53) runs from one (p_s on candidate 1)
to the other (p_e on candidate 0), 0.197 m across the strip — the
`{candidates: 2, matched: 0}`. Between the update and Stage 3, per Stage-4
step: before `remove_doubled_membranes` vertex 48 (p_e) is in 13 triangles;
the pass removes 8 triangles (94 → 86), four of them at 48; the (4a2)
tangency pinch-vertex split then gives one of 48's two remaining fans a new
vertex 53 at the bit-identical position (48 in 6 triangles, 53 in 3). Edge
(26,53) then has exactly one triangle in A's cylinder patch (face 2) and one
in B's plane patch (face 5) and lies on both patches' cycles — the A|B seam
signature of F0058's (37,58) and R0063's (69,77). Every refined rerun repeats
it (edges (42,77), (74,125), (134,225); 4 removed at the far endpoint each
time). So class 1 is ONE mechanism on all three cases: after the update the
two operands' patch CDTs produce coincident triangles, and N41's cross-operand
cancel deletes them as a "zero-volume fin". N41's premise (a membrane
contributes nothing to the represented point set) holds for the mesh, not for
the exact surfaces: here the two triangles stand for a cylinder and a plane
that are a sagitta apart. The paper has no such pass; what it has is the
per-triangle bound (§4.1.2) and the §4.5.2 refinement it feeds — the two
triangles are within d(T) + d(T') of each other without intersecting.
Recorded as increment 2's class-1 work item: the cancel must not read two
operands' coincident CDT triangles as a fin.

**The three classes are mostly ONE (2026-11-04, measured).** Census: triangles
`remove_doubled_membranes` removes per §4.5.2 rung (trial probe at the two
steps around it), on `probe-control` (main + probes, I2d ON) against
`trial-no-i2d-2` (I2d OFF), same machine and build dir:

| case | class | main: removed per rung | no-I2d: removed per rung |
|---|---|---|---|
| F0058 | 1 | 0 | 48, 32 |
| R0046 | 1 | 0 | 8, 8, 8, 8, 8 |
| C0052 | 2 | 0 | 16, 16, 36, 80, 152 |
| C0054 | 2 | 0 | 16, 30, 60, 118, 236 |
| P0057 | 2 | 0 (two rungs) | 18, 34, 66, 124, 230 |
| F0060 | 3 | 0 | 20, 32 |
| C0103 | 3 | 0 | 0, 0, 0, 0, 0 |

(R0063 from the 2026-11-03 probes: same chain.) The pass is a strict no-op on
main for all seven, and with the refusal off it fires on every rung of six,
growing with density — refinement does not separate the coincident
triangles, so §4.5.2 cannot converge on them. **Seven of the eight
CORRECT → ERROR cases are one mechanism**: the update's patch CDTs give two
operands identical triangles and N41 cancels them; Stage 3 (class 1), the
Stage-5 pair-chord certificate (class 2: "its ends lie on different
branches") or the manifold gate (F0060) then reports the hole. C0103 alone is
not this; it is the open anchor. The I2d refusal is what hides the mechanism
on main: it keeps the relocated triangles, which never coincide.

**C0103 anchored (2026-11-05): the same root, as an EDGE.** A is a cylinder
r = 0.5 on the z axis, B a box with faces x = 0.2 (face 3) and z = 1
(face 0); the triple points are (0.2, ±0.458, 1). Under the trial (probe
`NONMANIFOLD_SITE_PROBE`) the cylinder patch's update CDT joins the two
triple points by a chord that is straight in the (θ, z) chart — a 132° span
— and lifts to the 3D secant through the cylinder's interior, 0.3 deep on
r = 0.5: exactly B's box edge x = 0.2, z = 1. The edge (23,39) then carries
four triangles (two of A's cylinder, one of each B plane), and the shell
reads χ = 3 (`s4-shell-euler double-cover edge`) on every rung. On main the
same patch is the census's one `ChordDegradation` refusal and the case is
CORRECT. **So all eight CORRECT → ERROR cases have one root:** the update
CDT draws a chord between two intersection-curve vertices that the other
operand's mesh already holds as the same simplex — a triangle (seven cases,
cancelled by N41) or an edge (C0103, a double cover). The two surfaces are
apart there by the chord's own d(T) (C0103: 0.3; R0046: the cylinder
sagitta); the triangle's bound, carried as §4.1.2 says, is what certifies
the two meshes are NOT separated there. Retiring I2d therefore needs a
consumer that reads that bound at exactly these simplices — which is
increment 2's design question (owner sign-off pending: §4.4.1 `:566-571`
says to recalculate d(T) "to maintain controllable error"; whether a new
boundary triangle whose d(T) exceeds the distance to the other operand is a
§4.5 failure is not stated in the paper).

**C0103 is NOT curve under-sampling (2026-11-05, measured).** An independent
re-read proposed that the 132° chord came from §4.3.4 running after the
update (N81) and skipping conic arcs, leaving the curve under-sampled when
the CDT ran. Trial probe (`[trial-path]`, the cylinder patch's cycle between
the two triple points, at update time, rungs 1–5): the top-rim path carries
6 / 9 / 17 / 31 / 61 vertices (18° → 2.25° spacing) and the z = 1 arc path
16 / 30 / 54 / 106 / 206 — every curve is sampled. The patch is L-shaped in
its (θ, z) chart (all θ for z ∈ [0, 1], θ ∈ [−66°, 66°] for z ∈ [1, 2]) and
has **zero interior vertices at every rung** (a Stage-1 cylinder is
rim-to-rim). The CDT of a boundary-only L joins the two re-entrant corners by
the chart-straight line z = 1 — interior to the patch, an arc on the
surface — and its lifted edge is the 3D secant, d(T) = 0.3 on r = 0.5. So the
re-sited §4.3.4 does not answer C0103; what does is an interior surface
point where the update's triangle cannot carry the surface (Fig. 11(c)
`:564-566` generalized, the re-read's remedy 2), which is the 2026-10-31
refine-to-budget trial's operation in a narrower trigger.

**Increment 2 (2026-11-06): owner sign-off, the separation built, the
retirement measured — and blocked.** The owner signed remedy 2 ("go ahead
with remedy 2", 2026-11-06): where an update triangle cannot carry its
surface because the other operand already holds the same simplex, insert
the surface point there and re-triangulate — Fig. 11(c)'s "we insert a
point to ensure that the topology of the trimmed mesh patch aligns with the
trimmed surface" (`:564-566`) generalized from an empty loop to a coincident
simplex, the nearest paper class being §4.5.4's "new intersections that may
arise during mesh updating" (`:752-757`). Built as
`stage4_construct::separate_coincident_simplices`, run inside
`update_patches_ex_with_bounds` on the batch's wholesale plans before the
write-back: a curved plan's new triangle whose sorted vertex triple — or an
interior edge whose vertex pair — is a simplex of the OTHER operand's
post-update mesh gets the surface point at its chart centroid (edge: chart
midpoint), lifted exactly onto the surface, and the patch is re-planned
(`rebuild_patch_separating`); rounds repeat to `SEPARATE_ROUNDS = 8`; a
refused or boundary-changing re-plan keeps the previous plan. **The trigger
is narrower than the signed one:** the signed reading was "d(T) larger than
its distance to the other operand"; what is built is that test's
distance-zero instance (an identical simplex — exact, tolerance-free), the
only one measured. A near-coincident pair (0 < distance < d(T)) is not
separated; no case is known to need it. Pins:
`stage4_construct::tests::a_coincident_cross_operand_triangle_gets_its_surface_centroid`,
`::a_coincident_cross_operand_edge_gets_its_surface_midpoint`,
`::a_planar_patch_is_not_separated`.

Measured (main dev machine, 12 jobs, every oracle in force incl. O5):
- **With I2d in force (what lands):** 0 separations over the corpus; all 374
  categories identical to main (360C / 0W / 9E / 5EE / 0T). On today's mesh
  the pass never fires — the refusal keeps the relocated triangles, which
  never coincide.
- **With the I2d refusal off (trial `n106-inc2-trial`, never lands):**
  360C / 0W / 9E / 5EE / 0T, all 374 categories identical to main. 32
  separations, 0 refused, in exactly the eight 2026-11-03 cases (F0058 R0046
  R0063 C0052 C0054 P0057 F0060 C0103) plus C0053, P0008, P0009, P0027,
  R0023 — **all eight CORRECT → ERROR cases convert.** So the single root
  anchored 2026-11-04/05 was the whole of what the refusal hid from the
  corpus.

**The retirement does not land (branch `n106-inc2-land`, 04dc62b9:
the I2d refusal, the I2e seed grid and the `local_fig11a_patch_plans` arm
deleted, d_ε dropped from the rebuild API).** The rewrite tier fails two
PIPELINE-MESH volume pins: `n2_rim_mint_adversary::corner_in_band_refines_membership_no_phantom_junction`
(signed volume of the yang output mesh 24.01 against its measured band
30–31) and `tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points`
(1.606 against 2.082); the always-on test-harness suite adds one more,
`si5_analytic::analytic_fixtures_match_the_exporter` (the drilled_block STEP
fixture changes — exported geometry moves). The corpus cannot see this: its volume oracle reads
kernel-v2's re-tessellation of the analytic output faces, and C0058 itself
reads CORRECT. This is the 2026-10-16 regression the I2d budget was added
for, now re-measured with the isometric chart as this entry asked — it is
NOT the anisotropic chart's slivers. A Stage-1 cylinder carries vertices on
its rims only (N5), so an accepted patch CDT of a sparse boundary joins far
θ by secants (the C0103 chord's d(T) = 0.3 on r = 0.5 is the same shape), and
the mesh carries d(T) far above d_ε. The paper does not reach this state:
its §4.1 tessellation samples the surface interior at d_ε (`:357-378`), so
the CDT "maintains the d_ε constraints" (`:548`) from its input, not by a
check. The missing piece is therefore Stage-1 interior sampling (N5 / F5,
"Stage 1 as §4.1"), not a Stage-4 refusal or refinement — the I2d refusal
and I2e grid stand in for it until it lands. Increment 3 (retire I2d / I2e /
the arm) waits on that, or on an owner ruling that the pipeline-mesh volume
pins are not the contract (the output B-Rep is analytic, and past Stage 5
kernel-v2 reads the yang mesh only to find which side of a torus rim a band
lies on, `kernel-v2/src/recover.rs:712`; inside the pipeline the §4.5
triggers read it, and with the refusal off they held the corpus).

**Owner ruling (2026-11-06): keep the refusal until F5 lands** ("keep the
refusal until F5 lands"). The I2d refusal, the I2e seed grid and the
`local_fig11a_patch_plans` arm stay in force as the stand-in for §4.1's
interior sampling (`:357-378`); increment 3 (their retirement, branch
`n106-inc2-land`) is re-run once F5 gives curved Stage-1 patches interior
samples, and lands only with the three pins above green, not re-pinned.

**Home moved (2026-11-12, plan revision; no code change).** Retiring the I2d
refusal is now an item of roadmap **F5b**, next to the one CDT per face with
interior sampling it waits on (owner ruling 2026-11-06), so F2 closes without
it. The increments already landed here are unchanged.

**The refusal on the domain chart (2026-11-20, F2 item 2 increment 3).** The
update's patch rebuild is `rebuild_patch_domain` for every surface (N122), so
the I2d comparison and the I2e seed grid now run on the parameter-domain
chart, on sphere and torus patches too (torus patches rebuilt on the corpus 7
→ 20). The grid's spacing is the replaced triangles' widest extent along an
axis the surface curves in, as an arc length at the chart centre. **Measured,
both rebuilds on every plane, cylinder and cone patch of the corpus (16,249):
the strict comparison `new > min(old max, d_ε)` is decided by rounding on 505
cone patches of seven gear cases** (R0003, R0019, R0032, R0044, R0047, R0053,
R0081) — the rebuild returns triangles whose bound equals the budget to 1
part in 10¹², and the two charts' azimuth branches round d(T) differently
(304 refused by the old chart only, 201 by the new only; corpus held either
way). The equal bounds belong to DIFFERENT triangles: a trial in which every
triangle the CDT returns unchanged keeps its replaced bound (§4.4.1
recalculates d(T) only "for the newly generated boundary triangles",
`:566-568`) changed no decision on the corpus — 0 of its patch rebuilds, all
374 geometry hashes identical — and was not landed. Which triangles tie is
not read yet. Any change that moves a patch's azimuth branch or its CDT's
tie-breaks moves these seven cases' geometry; that is this comparison, not a
mechanism. It goes with the refusal (F5b).

### N107 — the §4.3 domain test on a curve's interior is a one-sided certificate, answered by §4.5.2 only

**Paper.** §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:528-532`): "if
there is no solution in one of the two parametric domains, we regard it as a
solving failure". §4.3.4 (`:579-583`) inserts, between two consecutive
optimized points p and q, the point m that "the midpoints of their parameter
domains" optimize to — "an intersection m between p and q", an intersection
point like any other and so held to the same two domains. §4.5 (`:656-659`)
collects "the point pairs that cannot converge to a distance of 0 within
their domains"; for a region bounded by two successfully optimized points it
first re-optimizes "by allowing the points across the boundaries" (§4.5.1,
Fig. 12 `:626-637`: "the intersection of the meshes is shifted onto S2,
completely bypassing S1"), and refines locally when that fails (§4.5.2).

**What the code did.** Stage 3 types a mesh intersection edge with the SSI
curve through its two endpoints (`stage3_ssi::build_intersection_curves`) and
§4.3.4's inserts are closed-form evaluations of that curve
(`stage4_construct::collect_inserts_rec`, matrix 4.3-22). Nothing asked where
the curve runs between the endpoints. Measured on F0076 moved rigidly
(2026-11-14, `docs/yang_tail_triage.md`; N82 amendment): a 24.4 mm mesh chord
between two exact points of wall ∩ cylinder, both on the cylinder's base rim,
was emitted as the arc of that ellipse between them, which runs 41 mm below
the rim where the cylinder face does not exist. The body was closed, every
vertex on its surfaces, 1.7469e-7 m³ too large, the failure set empty.

**What the code does now.** `stage4_correct::curve_domain_postcondition`
(end of Stage 4, beside the T2 boundary-point certificate) samples the arc
each typed intersection edge will carry (`boolean::failures::sample_output_edge`,
the arc as kernel-v2 reads it) and reads every interior sample against the
creases (`stage4_boundary_curve::CreaseIndex`) of each input face the edge's
triangles are attributed to. `face_sides` gives each crease's divider the
side its face occupies and a margin: the face's largest triangle deviation
from its surface, or the operand's rim chord bound for a face with a curved
boundary (§4.2.1, `:449-450`: the surface is within d_ε of its mesh). The
side is the one every Stage-1 mesh vertex of the face lies on, kept only
when the face's mesh TRIANGLES do not extend to the other side by more than
the margin (`divider_range_on_triangle`; that extent is the crease's
`reach`). A sample beyond a divider on the other side by more than the
divider's evaluation band plus the margin plus the reach is a
`CurveLeftDomain` site (T9) naming the faces on the edge;
`boolean::refine_loop` refines them. F0076's site clears
at the first rung (×2 puts a rim sample in the window), all 72 rim phases
build the document's exact volume, and the corpus is unchanged
(360C / 0W / 9E / 5EE / 0T, every result line identical but F0064's error
text).

*Where it is read, 2026-12-09.* The certificate reads the arc the output
will carry, so it is read where the edge has the two faces the output gives
it. On today's order that is the end of Stage 4. On the unwired §4.4.2
order (`boolean::CLASSIFY_AFTER_UPDATE`, N80) Stage 4 holds the whole
arrangement, and a mesh edge of one operand's crease that lies in a face of
the other carries three surfaces there and is given no curve — the F0076
chord itself is one, being an edge of the cylinder's base rim — so the read
moves to the kept mesh, after `keep_op_triangles_after_update`, on the
typing emission uses (`stage5_topology::reconstruct_topology_stage4`). Read
in Stage 4 that order returned the nine-face union with an empty failure
set. Pin `tests_unit/s442_classify_after_update.rs::a_curve_on_an_operands_own_rim_is_held_to_its_faces_after_the_keep`.
Today's order is unchanged.

**How it departs from the paper.**
1. *A certificate, not membership.* The paper tests the point against the
   surface's trimmed parameter domain. This reads a side per crease, so it
   is silent where (a) the arc leaves its face by less than the margin — the
   face's own d_ε; (b) the face's Stage-1 mesh lies on both sides of that
   crease's divider (a face not convex toward the crease, a full cylinder's
   seam, a plate against the cylinder of its own rounded corner); (c) the
   crease is a `SurfacePair` edge, which `CreaseIndex` declines; (d) the
   divider is a cone (a hyperbola's or a parabola's crease on a planar
   face), whose range over a triangle `divider_range_on_triangle` does not
   bound. It never fires on an in-domain point, given §4.2.1's bound.

   *Correction, 2026-11-15.* As landed on 2026-11-14 the side was read from
   the mesh VERTICES alone, which is the mesh only against a plane. A circle
   crease on a planar face has its cylinder as divider; a plate's vertices
   are all on or outside the cylinder of its rounded corner, and the plate
   covers that cylinder's disc. A hole drilled there (r 1.5 mm, 4.24 mm
   from the centre of a 5 mm corner) read as leaving the cap: 21
   `CurveLeftDomain` sites at the natural run, 320 at density 16, and the
   subtraction refused — test-harness
   `board_with_arc_corners_cutouts_keepouts_cw_winding_and_thickness_expr`,
   red in CI on `fe13dfaf` (the corpus, the sweep and the rewrite tier hold
   no such plate). The triangles are now read; pins
   `kernel-v2/tests/s43_curve_domain_rounded_corner_hole.rs` and
   `tests_unit/s43_curve_domain.rs`, both red with the reading switched off.
2. *Curved edges only.* A `LineSegment` intersection edge (plane × plane) is
   not read; a straight chord between two points of a face leaves it only
   where the face is not convex, which is case (b).
3. *§4.5.2 is the only answer.* The paper's first strategy continues the
   curve across the boundary onto the neighbouring surface (Fig. 12 c–e) —
   on F0076 that is the base disc, whose intersection with the wall is the
   very chord the mesh carries. The code has no such continuation for an
   edge's interior (the vertex form is `s451_plan_repairs`, N90); it refines.

**Remediation.** Roadmap F5a (the parameter-domain substrate) replaces the
side reading by membership in the face's trimmed parameter domain, which
removes (a)–(c) and covers straight edges; F3 (§4.5 locality and
collection) owns the continuation of item 3. Matrix rows 4.3-14 and 4.3-22.
Pins: `crates/yang-rs/tests/s43_curve_domain.rs` (the F0076 site at 72 rim
phases; red with the record line removed, at phase 10°),
`tests_unit/s43_curve_domain.rs`. Two mock-backend fixtures fed
`boolean()` a hand-built tube whose cap ellipse ran 0.31 and 0.07 past the
box face it was attributed to (`yr10_stage4_relocate::t4_ellipse_edge_relocates`,
`yr22_adversary::adversary_regression_cylinder_ellipse_still_on_curve`) — an
arrangement no backend can return, and T9 refused it; their boxes are now
slabs that hold both caps, the assertions unchanged. **State: OPEN** (found
2026-11-14).

### N108 — a crossing disc pair has no §4.5.5 overlay; the arrangement is trusted to see the two caps as coplanar

**Paper.** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:718-731`): "As our
discretization method does not maintain coplanarity in triangle meshes
because of floating-point error introduced in discretization, it may lead to
incorrect Boolean operation results. Therefore, it is necessary to check
coplanar planes and perform 2D Boolean operations before mesh
discretizations. … The overlapping part is replaced by a trimmed common
planar surface, and identical meshes are generated for both models in this
part."

**What the code does.** `stage0/disc_pair.rs` `build_disc_disc_containment`
builds the overlap for two coplanar discs when one contains the other or
the two are the same circle. When the rims CROSS (a lens) it returns
`DiscPair::Empty` — the value for a pair that does not overlap in the plane —
and its comment says why: "the two caps keep their default conformal Stage-1
fans and cherchi's coplanar arrangement … resolves the coplanar lens
directly". Stage 0 then only snaps the loop vertices onto the pair's plane.
No 2D Boolean runs, the lens corners (circle ∩ circle) are not computed, and
the two meshes share no vertex.

**Why that is the paper's own failure case.** cherchi-rs arranges coplanar
triangles exactly, on the f64 coordinates it is given. Vertices snapped onto
an axis-aligned plane share one coordinate bit for bit, so the triangles are
coplanar in exact arithmetic. Vertices snapped onto an oblique plane satisfy
its equation only to rounding, and the two fans are not coplanar.

**Measured (2026-11-15, F0094: two cylinders extruded opposite ways from one
sketch plane, rims crossing on a lens of 0.1518).**
- Unmoved (plane z = 0): the meshes handed to the arrangement
  (`YANG_STAGE0_DUMP_DIR`) are each operand's 13-gon fans, byte-identical to
  the pre-Stage-0 meshes, no vertex in common; every cap vertex has z = 0.
  The arrangement returns a 22-triangle patch carrying both operands'
  surfaces (`YANG_KEEP_PROBE`), and the union is one body.
- Motion 0 of the rigid-motion sweep: Stage 0 finds the same pair with the
  planes bit-for-bit opposite and gap 0 (`YANG_COPLANAR_PROBE`); the cap
  vertices are within 1.7e-16 of the plane; the arrangement splits nothing
  (96 triangles in, 96 kept, no shared patch); yang returns each cylinder
  whole. The failure set is empty. The feature engine reports `Add: target
  body(ies) … remain disjoint from the tool; kept as separate bodies` and
  the document holds two bodies in face contact. Motions 1 and 2 fail the
  auto-union loudly; motion 3 is motion 0's result.
- The subtract of the same shape is loud for a neighbouring reason
  (`m8_disc_coplanar::disc_disc_crossing_subtract_is_loud_until_exact_arc_crossing`:
  the rim crossing is the chord ∩ chord point, off its cylinder, T8).

**How it departs from the paper.** No 2D Boolean before discretization and
no identical meshes on the overlap for this pair class; matrix row 4.5.5-07
is PARTIAL on it. N25's "faithful §4.5.5" does not hold for a crossing disc
pair.

**Remediation.** Roadmap F6: the two-disc lens through the same §4.5.5
overlay as every other pair — exact arc ∩ arc corners inserted in both rims
and their laterals, the lens meshed once and handed to both operands.
Customers: F0094 moved rigidly (4 of 4 motions), and the loud subtract pin
above. **State: OPEN** (found 2026-11-15).

### N109 — vertex parameter coordinates come from a closed-form inverse, not from Stage 1's samples

**Paper.** §4.1 (`refs/text/yang2025_hybrid_boolean.txt:371-374`): "The
vertices of the generated mesh are directly sampled from the refined NURBS
patch … so the u-v parameters for each vertex can be assigned
accordingly." §4.2.3 (`:510-519`) then maps each intersection point back to
both surfaces "using barycentric coordinates by querying the triangles that
intersect at that point". The paper never projects a 3D point onto a
surface.

**What the code does.** F5a increment 3 (spec
`specs/yang_f5a_surface_interface.md` §4) carries a `VertexParamMap` in
lockstep with the mesh vertices from the Stage-2 hand-off to the Stage-5
exit (`param_surface/carried.rs`). §4.2.3 is built as the paper states it:
`VertexParamMap::for_arrangement` interpolates each arrangement vertex's
(u, v) in its source triangle (`la.source`), with periodic corners unwrapped
and a pole or apex corner left out of the azimuth. But the (u, v) it
interpolates from, and every (u, v) assigned after Stage 2, come from
`AnalyticInverse::inverse` — the closed-form parameters of the closest
surface point:

- Stage 1 / Stage 0: every operand vertex, on each face it is a triangle
  corner of (`VertexParamMap::for_operand`). The tessellators build their
  points from angles, but in frames not yet shown to be the pinned
  embedding's, so they do not write those angles.
- Stages 4–5: a moved vertex is re-inverted, seeded with its old (u, v) for
  the branch (`move_vertex`, `moved`, `merged_into`); a CDT seed, an on-curve
  insert, or a vertex a collapse put on a new face gets the inverse on the
  face its triangles are attributed to (`settle`).

Nothing reads the map. `YANG_UV_CENSUS=<file>` measures it per stage.

**How it departs from the paper.** A projection stands in for sampling. For
the analytic instances the inverse is exact on the surface (pinned:
`param_surface::tests::inverse_undoes_eval`, `inverse_is_the_closest_point`),
so on a Stage-1 vertex that lies on its surface it returns the sampled
parameters to rounding. Not every Stage-1 vertex does: Stage 0 mints corners
on chords (C0048: a chord ∩ chord corner at radius 1.4676 on a 1.5 cylinder),
and for those the inverse names the closest surface point, which no sample
ever was. A B-spline has no closed-form inverse; F5b's Stage 1 must write its
sampled (u, v) instead.

**Measured (2026-11-17, `YANG_UV_CENSUS`, the 315 corpus cases that reach
Stage 2; release, geometry hash identical on 374 against a control).** No
vertex a triangle uses lacks (u, v) at any stage; the inverse refused
nothing; every entry evaluates. Largest `|s(u, v) − p| / d_ε` on curved
faces: Stage 1 0.999 (F0067; the chord-minted corners above), Stage 2 23.3
(R0004; §4.2.3's coordinates are approximate, `:518-519`), after the
Stage-4 relocation pass 3.47 (P0005), at the Stage-5 exit 1.005 (C0117).
Largest `|s(u, v) − p|` on planes: 6.2e-8 (R0098, Stage 2). `settle` added
285,907 entries by incidence across the corpus (CDT seeds, on-curve inserts,
collapse survivors).

**Remediation.** F5b (Stage 1 as §4.1, the B-spline instance) writes the
sampled parameters at Stage 1 and Stage 0; F2 (§4.4.1 on the parameter
charts) and F4 (§4.3 in (u, v, s, t)) move vertices in parameters
themselves, which retires the re-inversion of a moved vertex. What remains
after that is the inverse for points the pipeline still builds in 3D, each
a recorded fast path with a pin. **State: OPEN** (found and built
2026-11-17).

### N110 — `envelope_prepass` rewrites cylinder loops analytically and mints patchless `env_extra_faces`

**Paper.** §4.4.2 (`refs/text/yang2025_hybrid_boolean.txt:583-596`) restores B-Rep faces exclusively by segmenting kept mesh triangles along boundary curves ("All the patches are found if all the triangles in the mesh Boolean results are accessed"), while §4.5 (`:667-670`), §4.5.2 (`:659-677`), and §4.5.4 (`:752-758`) resolve insufficient discretization resolution and illegal crossings through local mesh refinement.

**What the code does.** At Stage 6 (`stage5_topology/emit.rs:182-195,1598-1625`), `envelope_prepass` (`stage5_envelope.rs:1357`) fires for `Cylinder` patches under `Union` or `Subtract(InputId::A)` with one partner/owner plane pair having `band_frac >= 0.7` below chord-sagitta `observability_floor` and a cycle carrying `>= 3` ambiguous vertices (`:979-1127`). It selects live conics by exact half-space signs against planes and masking walls (`:499-718`, signs at `:620-660`), rewrites owner and planar-neighbor cycles (`:1420-1490`), assigns conic `env_overrides` to `on_conic` chords (`:1507-1569`), and emits detached notch strips as standalone cavity-sense `env_extra_faces` (`emit.rs:1598-1625`).

**How it departs from the paper.** Instead of refining coarse regions under §4.5.2/§4.5.4, Stage 6 performs analytic §4.4.2 inside/outside classification, mutates B-Rep boundary cycles without updating mesh triangles, and synthesizes `BRepFace` seals that correspond to no kept mesh patch (`yang_2025_audit.md:697,701,721,750`).

**Remediation.** Roadmap F3: detect sub-sagitta weaving intersections via §4.5.4 on updated meshes and resolve them through §4.5.2 local refinement (`docs/yang_faithfulness_roadmap.md:254-280`), retiring `stage5_envelope.rs` and `env_extra_faces`. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

### N111 — `merge_same_plane_patches` merges coaxial same-sense cylinder patches across B-Rep boundary edges

**Paper.** §4.4.2 (`refs/text/yang2025_hybrid_boolean.txt:586-590`) partitions retained triangles into patches bounded by both intersection curves and original B-Rep boundary curves ("segments the mesh Boolean results into patches along the boundary curves, which correspond to either the original boundary curves or the intersection curves"). §4.5.5 (`:723-730`) specifies pre-discretization 2D replacement only for coplanar planes.

**What the code does.** Across five callers (`stage4_correct.rs:465`, `stage4_construct.rs:3441,4400`, `stage4_chain_decimate.rs:815`, `stage5_topology/construct.rs:65`), `merge_same_plane_patches_with_side_labels` (`stage4_correct.rs:681-875`) assigns each non-degenerate `Surface::Cylinder` patch a `SurfKey::Cyl { axis, anchor, radius, reversed }` (`:744-771`). Union-find merges any two edge-adjacent patches when `side_labels` agree (if provided) and `reversed` matches, `|ri - rj| <= TAU_WORK`, `|ai·aj| >= 1.0 - TAU_WORK`, and anchors match componentwise within `TAU_WORK` (`:776-808`). Merged patches take minimum `attribution` (`:860-863`).

**How it departs from the paper.** Post-flood union-find merges distinct input `Cylinder` faces across original boundary edges using `TAU_WORK` geometry matching, even without Stage-0 `PairCylinder` overlap (`N103`), dropping internal seam curves that §4.4.2 preserves (`yang_2025_audit.md:698,720,750`).

**State: RESOLVED 2026-12-05** — the cylinder arm is deleted; the merge reads planes only (N123). It was OPEN from 2026-11-17 (the matrix re-audit's out-of-scope list named it) and never signed.

**Who needed it** (2026-12-05, one binary at `e2687aff` with the arm switched off, the switch since deleted). On the corpus no category moves and two detail strings do (`C0044`, `C0048`: where the on-surface maximum is read). On the rotation sweep no status moves, 1,386 OK / 104 ERR / 6 DIFF with the arm on or off; nine lines differ in `hash`, all of `C0044` and `C0048`. Every yang-rs and kernel-v2 test passes with it off. `C0044` is a cylinder extruded on the cap of another of the same radius: with the arm the union had one lateral face, and without it it has the two lateral faces of its operands and the cap's rim circle between them, which is §4.4.2's result — the rim is an original boundary curve of both. `C0048` stacks the same way and takes later features. The update no longer meets a patch of two cylinder faces, whose parts the d(T) budget refused (N106, the `C0044` / `C0048` remainder of the face-by-face update of 2026-12-01).

**A customer the corpus and the sweep do not hold** (bisected 2026-12-30). The contact matrix's `cm_05_cylinder_cylinder_coincident_overlap_intersect` — two coaxial cylinders of one radius sharing their lateral surface over part of their height — was CORRECT with the arm and is a loud `RefinementExhausted` (`OffSurfaceVertex` on the shared cylinder) from `48734fd4` on. There the arm was standing in for Stage 0's shared trimmed surface on a coincident cylinder pair (§4.5.5, N103); the run is a named dip against F6's Stage 0, `docs/yang_tail_triage.md`.

**Pin.** `kernel-v2/tests/f6_coincident_cylinder.rs` `stacked_coaxial_cylinders_union_keeps_the_rim_between_them` (red with the arm: three faces for four).

### N124 — a vertex on three or more surfaces, exact to roundoff on each, is frozen before Stage 4 relocates anything

**Paper.** §4.3 optimizes each intersection point of two surfaces to "a distance of 0 within their domains" and §4.5 collects "the point pairs that cannot converge" (`refs/text/yang2025_hybrid_boolean.txt:641-642`). A corner "where more than two surfaces meet" is named only as the place boundary points must not glide past (Fig. 13, `:641-651`); the paper has no test that takes a point out of the optimization beforehand.

**What the code does.** `stage4_correct.rs` (the "pre-scan exactness certificate", built for the Stage-1 rim-junction mints of N2 / N82) lists each vertex's distinct incident surfaces. A vertex with three or more, whose distance to every one is within `junction_certificate_band` (`TAU_WORK.max(8·ε·L)`, N31), goes into `exact_junctions`: it is skipped by every curve-map insertion, so no relocation moves it and none of the per-curve-type junction audits reads it.

**How it departs from the paper.** It is a convergence test taken before the first step, on a point of three or more surfaces where the paper's is on a pair, and what it bypasses is our own enumeration of junction kinds (line∩line, ellipse∩circle, circle∩plane-pair line, …), which the paper does not have either. The audit carried it as unledgered ("Code with no paper row"). It is re-read with roadmap F3 L2b, where those audits get their paper answers.

**The reading was not a distance (fixed 2026-12-22).** The test called `surface_value_and_normal`, whose cone arm returns the radial residual `l − |h|·tan α`: the distance times sec α. The Newton solvers were moved off that form on 2026-08-19 (`surface_distance_and_normal`; a raw cone residual overshoots), and every other reader of the band already used the distance; this test and `stage4_boundary_curve::surface_distance` (the on-crease test) had not been. On a cone of half-angle 88.95° the factor is 54: R0081 under sweep motion 1 has a vertex where two planes and two near-flat cones meet, 4.2e-14 from the second cone, read as 2.3e-12 against a band of 1.0e-12. Not frozen, it reached the line∩line residue audit with four surfaces (the triple-corner block admits three) and stopped as `LocalRefinementRequired`; the §4.5.2 loop carried the same stop at every rung to ×64. Both readers take the distance now; `boolean::failures::off_surface_vertex_sites` loses the conversion it applied on top of the helper.

**Measured** (one tree, a print-only census of every decision the distance would flip, then the change; release, 900 s). Corpus: 217 flips in five cases; sweep: 1,316 in eight. Pre-scan freeze: 888 sweep readings in R0003, R0032, R0044, P0014, R0053, R0008 and R0081, every one a vertex 3e-15 … 1.2e-12 from a cone of half-angle 86° … 89.97°. On-crease test: 36, all R0003. The junction-mint postcondition and the crease-step test: none. Changed: corpus **360C / 0W / 9E / 5EE / 0T**, no category and no detail string moving; of the eight cases' 40 sweep lines one moves, R0081 motion 1 ERR → OK (one body, χ = −4, exact volume 3.086050466925e-2, the unmoved build's), and the other 39 keep their hashes. Sweep 1,393 OK / 97 ERR / 6 DIFF. Rewrite tier pass; always-on harness 689 / 0.

**Not changed.** Stage 3's pair-curve membership (`stage3_ssi.rs`, the `SurfacePair` arm) reads the same raw residual against its own tolerance: P0049, a cone of half-angle 34.6°, has 82 points (76–82 per sweep build) between 1.6e-4 and 1.8e-4 from the cone that it refuses at 1.98e-4. That band is not a roundoff band and its consumer is curve selection (N7, N38); it is recorded here and left for the Stage-3 typing work (F4). The boolean junction mint (`boolean/junction.rs`) reads it too, with no flipped decision in corpus or sweep.

**Pins.** `tests_unit/s451_crease_domain.rs::a_vertex_on_a_near_flat_cone_is_on_its_crease` (R0081's own vertex, plane and cone).

---

### N123 — `merge_same_plane_patches` joins edge-adjacent faces on one plane across original boundary curves

**Paper.** §4.4.2 (`refs/text/yang2025_hybrid_boolean.txt:586-590`) segments the result into patches "along the boundary curves, which correspond to either the original boundary curves or the intersection curves". §4.5.5 (`:718-731`) replaces only the overlapping part of two coplanar planes of the two models by a common trimmed surface, whose boundaries "are regarded as intersection curves".

**What the code does.** After the flood fill by `(input, face)`, `merge_same_plane_patches_with_side_labels` (`stage4_correct.rs`) joins two patches that share a mesh edge when their inherited planes are one plane with one orientation (unit `(n̂, d̂)` within `TAU_WORK`) and, where side labels are given, the labels agree. The joined patch takes the smallest member attribution and is emitted as one face; the curve between its members becomes interior to it. Callers: the Stage-4 patch read (`stage4_correct.rs`, `stage4_correct/reversal.rs`), the update (`stage4_construct.rs`), chain decimation (`stage4_chain_decimate.rs`) and the Stage-5 construct pass (`stage5_topology/construct.rs`). The update rebuilds such a patch one face at a time (N2, 2026-12-01).

**How it departs from the paper.** The curve between two faces of one plane — an original boundary curve of an operand, or the boundary of a §4.5.5 overlap — is dropped, where §4.4.2 keeps both faces and the curve. The audit carried it as unledgered (row 4.4-21); cleanup §2b listed it for review.

**Who needs it** (2026-12-05, one binary at `e2687aff` with the plane arm switched off, the switch since deleted). Corpus: 360C / 0W / 9E / 5EE, no category moving, nine detail strings (`F0001`, `F0005`, `R0013`, `R0021`, `R0026`, `R0059`, `R0063`, `R0079`, `R0086`). Rotation sweep: 1,373 OK / 116 ERR / 7 DIFF from 1,386 / 104 / 6, 124 lines differing in 28 cases. Thirteen lines move:

| case | motions | without the merge |
|---|---|---|
| `R0015` | 0–3 | loud: `Stage-4 relocation region around vertex 71 is invalid: LocalRefinementRequired` |
| `R0079` | 0–3 | loud: `reassembled output would be non-2-manifold` |
| `R0021` | 3 | loud: the §4.5.2 loop ends with five `IllegalIntersection` sites |
| `R0023` | 1, 3 | loud: Stage 0's `coplanar input face pair` refusal (N25) |
| `R0023` | 2 | QUIET: one body of Euler characteristic 4, where the build with the merge has 2 |
| `C0043` | 0 | loud: Stage 3 `AmbiguousCurve { candidates: 1, matched: 0 }` |

Read on `R0023` only: a later feature of the document meets two faces on one plane where the merge leaves one, and Stage 0's overlay refuses a face that overlaps more than one coplanar face (N25). What the other four lack was not read.

**Remediation.** Roadmap F6 (Stage 0 and emission): the merge goes when a boolean whose operand carries several faces on one plane builds without it — the n-ary §4.5.5 overlay (N25) for `R0023`, the others to be read first. It is not removed as a dip: one of its customers is quiet. **State: OPEN** (found 2026-12-05).

### N125 — the Stage-1 face mesher's readings where §4.1.1–§4.1.2 are silent (UNSIGNED)

**Paper.** §4.1.1 (`refs/text/yang2025_hybrid_boolean.txt:316-321`): a
surface is "decomposed into piecewise rational Bézier patches", and a patch
whose distance to its quadrilateral exceeds d_ε "is subdivided into four
sub-patches until the tolerance is fulfilled". §4.1.2 (`:404-408`): "we
first triangulate the rectangular u-v domain until reaching the given
distance tolerance d_ε. Then, for each boundary curve, apply constrained
Delaunay triangulation … to retriangulate the two adjacent surfaces around
the boundaries", and the trimmed area is removed. The paper's surfaces are
NURBS patches with a rectangle of their own; ours are analytic surfaces
with no patch structure and faces trimmed out of an unbounded domain.

**What the mesher does** (`stage1_tessellate::face_mesh::mesh_face_on_chart`,
cylinder and cone chart faces since 2026-12-31), each a reading the owner has
not given:

1. *The base partition* is spans of at most a quarter turn, counted from
   the u = 0 of the surface's pinned frame.
2. *The rectangle* is the bounding rectangle of the face's loops on its
   chart.
3. *Both directions are split together* — a cylinder's straight direction
   with its curved one — and the level is one per face.
4. *One triangulation* takes every node inside the face together with the
   boundary. A triangle of grid nodes from more than one cell is not a
   cell Theorem A.2 was asked about; it carries its own d(T) like a
   boundary triangle (125 such triangles on 79 of the corpus's 3,718 face
   meshes).
5. *A node within a quarter of a cell of a boundary chord* (arc length) is
   left out. With no clearance `P0049` stops at assembly (`reassembled
   output would be non-2-manifold`): a node a hair from a chord makes a
   sliver the later stages cannot carry.
6. *A node beyond a chord as the surface sees it* is left out. A chord is
   straight in space and not on the chart, so the chart can hold a node
   inside the boundary that the mesh's own boundary has already passed;
   the triangle it makes faces against the surface. This is the trimmed
   area read on the mesh (15,141 nodes on 649 of the 3,718 face meshes,
   all on cones, whose rim chords sag along the surface as well as into
   it).
7. *A loop of one closed edge takes the direction its face needs*
   (`stage4_patch_chart::orient_undirected_loops`). `BRepFace` lists a
   closed circle by its edge alone, and the same edge bounds the face on
   its other side. Two loops round the axis, on a domain open across them,
   are the band between them however they are drawn; with a loop round
   the domain present a loop that goes round nothing is a hole; with none,
   the largest is the outer boundary. A torus band is not decided this
   way.
8. *An edge a face's list passes twice is a seam*
   (`stage1_tessellate::face_boundary_loops`) — as are two line edges
   between the same two vertices. It is inside the face and no part of
   its boundary; the chart cuts a band along it, and its samples are
   points the face holds.

**How it departs from the paper.** Items 1–3 choose a patch structure the
paper's input brings with it. Items 4–6 decide which grid points survive
the boundary's reconstruction, which the paper leaves to CGAL and to
[Diazzi et al. 2023]. Items 7–8 read a B-Rep the paper does not have: its
faces are trimmed patches whose loops are oriented curves in the patch's
own rectangle, and a closed surface's seam is that rectangle's edge.

**Built, not reached by a build.** A point the face holds before it is
meshed (`FaceInside::points`) is carried by the chart — on its cut, or
inside as input of the triangulation — and one within `TAU_MODEL·(1 +
scale)` of another vertex of the face is refused. No face is given one:
the junction mint is still spliced into a tube's finished triangles, and
only faces with holes reach the mesher, whose loops come one to a list.
The band family is increment 3 (spec §5c).

**Remediation.** The owner's reading of each
(`specs/yang_f5b_stage1_one_cdt_per_face.md` §7). Items 1–2 go when a face
carries its own patch and seam (D14), and item 7 when an edge carries its
sense in each face's loop. **State: OPEN, UNSIGNED** (2026-12-31).

Measured with the mesher wired (one build, 2026-12-31): corpus 359C / 0W /
10E / 5EE with no case changing category; rotation sweep 1,383 OK for
1,384, its one mover a render refusal that holds on the Stage 1 before it
(`P0007` motion 3); seed 6 190C / 7E / 3T for 185C / 12E / 3T, 0 WRONG.

### N112 — Stage-4 beyond-corner vertex collapse onto Stage-1 minted junctions (`trim_beyond_corner_phantoms`)

**State:** RESOLVED 2026-11-28 — the collapse is deleted, with the per-mint
plane data that only it read (`MintProvenance`, `PierceProvenance`,
`resolve_trim_beyond`, `owner_trim_planes`): the Stage-1 mints reach Stage 4
as a set of positions. It was OPEN from 2026-11-17 (named by the matrix
re-audit's out-of-scope list) and never signed.

**What it was.** Ahead of the §4.5.3 sweep, for each mesh edge joining a
Stage-1 minted junction `m` and a relocated vertex `v` with
`patches(v) ⊆ patches(m)`, `v` was edge-collapsed onto `m` when it lay
beyond one of the mint's owner planes by more than `TAU_MODEL·(1+scale)`,
on a second within `TAU_EVAL·(1+scale)`, inside the tangent-plane corridor
of the face's d_ε, and a flag allowed it. The flag was resolved from the
pierce-time convexity verdict **and the boolean operation**.

**Paper.** §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:528-532`) regards
a point with no solution in one of the two parametric domains as a solving
failure. §4.5 (`:652-656`) collects the pairs that cannot converge within
their domains and repairs them across the boundary (§4.5.1, `:635-657`) or
by local refinement (§4.5.2, `:659-677`). §4.5.3 (`:746-751`) removes the
next point of a reversed one. None of these reads the boolean operation and
none moves a point onto a junction.

**What it took** (2026-11-28, the kernel of c268f8ba, a print-only census
since deleted). 454 collapses on the corpus, in 14 cases: P0020 271, P0053
123, R0061 19, P0044 14, P0058 8, P0005 5, P0029 3, P0055 3, P0047 2,
P0052 2, and one each in P0051, P0054, P0057 and R0016.

| the vertex taken | collapses | what it is |
|---|---|---|
| past the mint's plane before it was relocated | 427 | A point of the mesh intersection, not a step that left its face. All 408 in P0020, P0053 and P0044 carry the face of the plane they lie on: a point of the curve inside its face, between two junctions (read on P0020 `v280`: on cylinder A2 and plane B86, between the mints on creases B85/B86 and B86/B87). 7 of the 427 carry no A face. Why the convexity verdict allowed the collapse at these was not read. |
| carried past the plane by its relocation step | 27: R0061 19, P0005 5, P0055, P0057 and R0016 one each | A step that crossed a crease of its face (`boundary_crease_crossed`): the paper's point with no solution within its domain. On P0005 these are the two middle vertices of the lens beside the edge joining two mints (spec `yang_f2_fig11b_cdt_input_merge.md` §8.12), whose tips are the same-point classes' (N55). |

**Deleted, and who takes the 27.** With the collapse off in one binary the
corpus `results.json` is byte-identical and no rotation-sweep status moves.

- R0061: the §4.5.3 sweep makes 32 removals for 13 — the 19 are reversed
  points of their chains.
- P0005: the natural density records a failure (a degenerate triangle,
  `RelocationDiverged`) and the §4.5.2 loop adopts at its second refinement;
  the sweep runs 4 times for 2 and makes 16 removals for 0.
- P0057: the boundary certificate reads the step in the natural run (T2,
  `v22 left B:5 across edge 29`; five failures recorded where the collapse
  left one, an over-covered edge) and the §4.5.2 loop adopts at its first
  refinement, as before.
- R0016: 4 sweep removals for 3. P0055 builds without a failure and with the
  same sweep removals; what takes its one point was not read.

The 427 stay in the mesh as the intersection points they are. P0020's
natural run records one failure for two: the non-manifold mesh it stopped
on (13 over-covered edges) was the collapse's own, and the refinement
region is 6 faces of B for 34.

**The folds went with it.** The lapping triangles the §4.4.1 update rebuilt
from a patch's own boundary (`rebuild_patch_folds`, N2; 2026-11-24: P0020,
152 collapses, 16 across a common neighbour of the point and the mint) were
made by this collapse. On the kernel before, the part rebuild ran on P0020 unmoved and under each
of the four rigid motions, and was refused once on R0050 under one motion
(a natural run the loop discards). Now it rebuilds nothing on the corpus or
the rotation sweep; R0050's refusal is unchanged. Seed 6 censused the same
(2026-11-29), and `rebuild_patch_folds` is deleted (N2).

**Landed** against the kernel of c268f8ba. `cargo test -p yang-rs` 1,544 passed (1,554 less
the 10 deleted); corpus 360C / 0W / 9E / 5EE / 0T, `results.json`
byte-identical; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes
status (15 differ in hash, mesh or geometry distance: P0005, P0020, P0058,
five each); §4.5.3 removals 2,453 for 2,412 on the corpus and 12,274 for
12,091 over the sweep; prospector seed 6 189C / 9E / 2T, no document changes
category or signature; rewrite tier green (3,600 passed, the 10 fewer);
always-on harness green (689 passed).

**Tests.** `tests_unit/p3b_beyond_corner_trim.rs` is deleted with the
function it tested (10 tests: 8 fixtures of the collapse,
`box_pierce_provenance_is_convex_and_on_plane`,
`resolve_trim_beyond_pins_the_op_owner_table`).

### N113 — Post-Stage-4 run- and group-level junction absorption (`run_absorption_attempt`)

**Paper.** §4.4.1 (`refs/text/yang2025_hybrid_boolean.txt:557-562`): "Next, through CDT we obtain valid discretizations of the trimmed meshes, see Fig. 11. ... The triangulation can be totally operated in the parametric domain, it maps boundary curves to boundary curves, and contains no flipping triangles since the intersection curves are regular." Fig. 11(b) (`:562-563`) merges a split-edge endpoint `p` too close to `q` inside that CDT; §4.5.2 (`:653-671`) resolves boundary/corner failures by local refinement.

**What the code does.** At `fold_merge_sites`'s fixed point in `run_fold_merge_passes` (`stage5_topology/fold_merge.rs:342`, `:821` `run_absorption_attempt`, called at `stage5_topology.rs:886`), `run_absorption_sites` (`stage4_fold_risk.rs:587`) walks each maximal same-curve boundary run's terminal `J` outward using `S4_PRE_POS` and collects vertices whose pre→post curve-parameter order vs `J` flipped with a minted chord inversion. Under I8 subset containment (`carried(victim) ⊂ carried(J)`), I13d rebuilds all victim-holding chartable fans (`rebuild_run_fan`); at I13d's fixed point, I13e groups triangle-sharing refused sites (`interlock_groups`, size ≥ 2) into joint fan rebuilds (`rebuild_group_fan`). Failing both, `:1199` calls `rehome_attempt`. Always-on in release (`YANG_441_RUN_ABSORB`, `YANG_441_GROUP_ABSORB`).

**How it departs from the paper.** The paper updates patches directly by parametric CDT before classification and refines boundary/corner failures via §4.5.2, never producing post-relocation multi-vertex boundary folds or interlocked fan groups to absorb in Stage 5.

**Remediation.** Retire into F2's §4.4.1 per-patch parameter-domain CDT update and F3's §4.5.2 boundary/corner refinement (`YANG_REPAIR_CENSUS` 2026-11-06: `absorb` fires 0 times on the main corpus, 1 time on seed 6). **State: RESOLVED 2026-11-21** — all three arms deleted, see the last amendment (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

**Amendment (2026-11-17, later): `rehome_attempt` enumerates surface types.** The last arm, §I13(f) corner re-homing (`stage5_topology/fold_merge.rs:1199` → `:1235` `rehome_attempt` → `stage4_rehome.rs:428` `plan_corner_rehoming`), is on in release (`stage4_rehome.rs:165`, `RehomeMode::On`) and admits a site only when its classifier (`stage4_rehome.rs:394-403` `classify`) counts exactly one `Cone` and two `Plane` carriers on the cut side and two `Cone` and one `Plane` on the rim side. That breaks the standing rule against enumerating surface types inside a general geometric rule. `YANG_REPAIR_CENSUS` (roadmap §5, 2026-11-06): rehome fires once on the main corpus (R0003). It retires with the rest of this entry (F2, F3); it gets no type-free generalization in the meantime. The SELECT/GROUP reports of the I13d/I13e selectors (`fold_merge.rs`) now print only in census mode or under the c441 log switch.

**Amendment (2026-11-21): all three arms are RETIRED** (roadmap F2, "retire the
repairs it subsumes").

- **Deleted.** `run_absorption_attempt` (I13d, I13e) and `rehome_attempt`
  (§I13(f)) in `stage5_topology/fold_merge.rs`; `stage4_rehome.rs`; the
  selectors `run_absorption_sites` and `interlock_groups` in
  `stage4_fold_risk.rs`; the fan rebuilds only they called
  (`rebuild_run_fan`, `rebuild_group_fan`, `rebuild_rehome_fan`,
  `fan_rebuild_core`, `delete_boundary_fan*`, `split_boundary_edge`,
  `drop_needle_corner`). About 4,100 lines of production code and 1,750 of
  tests. `run_fold_merge_passes` is now the corner merge alone (N2, amendment
  of the same date).
- **Where the arms applied** (`YANG_REPAIR_CENSUS` at `7caa1a89`, counting
  applies, not attempts):

  | population | builds | run / group absorption | corner re-homing |
  |---|---|---|---|
  | corpus, unmoved | 374 | 0 | 7 applies, all R0003 |
  | four rigid motions a case | 1,496 | 0 | 28 applies, R0003's four motions |
  | prospector seed 6 (189C / 0W / 9E / 2T) | 200 | 1 apply (X00000006-00180) | 0 |

- **What each of those six builds emits without them.** Measured first with
  the arms switched off in one release binary (a temporary switch, deleted
  before this commit), then on the landed code: the canonical geometry hash
  of R0003 unmoved, R0003 under its four motions and X00000006-00180 is the
  one it had. So are the other 30 builds of the seven corpus cases where
  the pass applies anything under rotation (F0064, F0067, P0027, R0003,
  R0050, R0070, R0095), and the other four seed-6 candidates where it does.
- **Every other build cannot differ.** The arms ran last in a pass, and a
  pass in which nothing applied ended the loop, so a build with no apply ran
  the same instructions as the landed code.
- **Corpus on the landed code:** 360C / 0W / 9E / 5EE / 0T, and the hash file
  equals the one taken before the change (all 374 outputs bit-identical).
- **Unread: why R0003 no longer needs re-homing.** The re-homing flip of
  2026-08-29 took R0003 from ERROR to CORRECT. The per-patch update, the
  typed emission and the §4.5.2 loop all landed after it; which of them
  answers R0003's sites is not measured.
- **No check replaces the arms**, because no measured build changes. That is
  an absence of customers, not a proof that a fold left in the Stage-5 mesh
  is seen downstream: the corner-merge trial of the same day found one that
  is not (P0027 under one motion, N2).
- **Standing rule.** `stage4_rehome::classify` was a general rule that
  enumerated surface types (one cone and two planes against two cones and
  one plane); it is gone with the arm. The `Surface::` inventory
  (`docs/audits/f5a_surface_matches.md`) now has 20 functions with a
  class-(b) part, from 22.
- **Checks not run:** a prospector seed other than 6.

### N114 — Post-weld collapsed-wedge triangle deduplication (`I6.5` / `wedge_reject_reason`)

**Paper.** §4.2.3 (`refs/text/yang2025_hybrid_boolean.txt:510-516`): "After the mesh intersection step, each intersection curve is represented as a sequence of vertices. Owing to the implicit point representations used in [Cherchi et al. 2022], we can directly map each intersection point back to both NURBS surfaces corresponding to the meshes using barycentric coordinates by querying the triangles that intersect at that point." §4.4.2 (`:576-579`) classifies only after §4.4.1 trims and updates both meshes.

**What the code does.** In `boolean_once_timed` step `(4)` (`crates/yang-rs/src/boolean.rs:2299-2303`, `:2443-2496`), after the post-Stage-2 `I6` near-weld, degenerate-drop, and `flip_for_op`, `wedge_seen` tracks each sorted welded post-flip triple. A duplicate surviving triangle is dropped via `wedge_reject_reason` (`:66-140`) instead of tripping `YangError::NonManifoldInput` (`:2608`) iff it has equal cyclic welded winding, equal `la.surface`, a shared raw edge whose opposite tips welded together, and single-valued same-input distinct parent triangles on the same operand B-Rep face (`tri_face`).

**How it departs from the paper.** Yang 2025 has no post-keep triangle deduplication step. Rounding implicit points to `f64` at Stage-2 exit (`4.2-22`), post-Stage-2 `KV10`/`KV15` near-welds before §4.4.1 (`N80`), and Stage-1 P3a junction mints (`N82`) collapse hair-thin same-face strips onto one triple (`F0016`).

**Remediation.** Retire P3a Stage-1 mints in F2 and move §4.4.1 before classification in F1 (removing `F0016`'s amplifier); retire the dedup by keeping exact coordinates across Stage 2 or adjudicating the `f64`-rounding near-weld under F7. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

### N115 — Stage 0 falls back to reverting exact on-curve mints off-curve onto tessellated rim chords

**Paper.** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:724-729`): "perform 2D Boolean operations before mesh discretizations ... The overlapping part is replaced by a trimmed common planar surface, and identical meshes are generated for both models in this part." When curves update existing meshes, §4.4.1 (`:557-560`) states: "Next, through CDT we obtain valid discretizations of the trimmed meshes, see Fig. 11."

**What the code does.** Because Stage 0 overlays already-tessellated `Circle`/`Ellipse`/`SurfacePair` chord rings (`N25`), moving chord subdivisions onto exact curves can invert overlay triangles (`tri_area <= 0.0`). In 1×1 Stage 0 (`stage0/mod.rs:2038-2085`), whenever flips and `stage0/reloc.rs` (`N86`) refuse — and `stage0/mod.rs:1950` skips `fig11_split_cavity` on ellipses — amendment-2 reverts each minted vertex (or qualified `CollapseGroups` unit) to chord `frame.lift` and restores merge partners; `settle_rim_chain_order` (`stage0/rim_chords.rs:1865-2027`) similarly reverts azimuthally inverted mints at quiescence. `stage0/nary.rs:754-774` has no `reloc.rs`, reverting any unflipped fold per vertex unconditionally; both paths leave `minted_mark = true` upon revert (`stage0/frame.rs:655-660,713` checks `frame.lift` residency before `self.minted`).

**How it departs from the paper.** Instead of running §4.5.5 pre-discretization or locally re-triangulating by §4.4.1 CDT + §4.5.2 refinement, Stage 0 silently moves exact intersection points back off the analytic curve (`R0013`, `R0059`, `R0099`). `N86` covers `stage0/reloc.rs` only, not this fallback.

**Measured 2026-12-05 (`YANG_REPAIR_CENSUS`, `s0_fold_revert`).** 199 vertices go back to their chord position in 10 corpus cases: `F0067` 68, `F0072` 40, `F0064` 27, `R0072` 26, `R0059` 16, `R0026` 12, `R0051` 3, `R0099` 3, `F0088` 2, `R0063` 2. Nine are CORRECT; `F0064` is the open tail row.

**Remediation.** Roadmap `F2` (`docs/yang_faithfulness_roadmap.md:248-249`) retires `stage0/reloc.rs` (`N86`) and this Stage-0 fold-revert fallback into the one §4.4.1 patch CDT, with `F6` aligning `stage0/nary.rs`. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

### N116 — Stage-1 override validation widens circle and ellipse acceptance by the chord sagitta to admit off-curve Stage-0 overrides

**Paper.** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:724-725`) and Fig. 16 (`:755-758`): "perform 2D Boolean operations before mesh discretizations ... In (d), the intersection part is replaced by one trimmed common planar surface for both models, and identical meshes are generated in this part. The common part and the other two parts share identical sampling points on their boundaries."

**What the code does.** Stage 0 feeds Stage-1 ellipse chords into `coplanar_overlay` (`stage0/frame.rs:1062`), resolves crossings in `resolve_rim_chord_vertex` (`stage0/rim_chords.rs:511-611`), and forwards `coords[vi]` via `collect_mixed_crossings` (`:1560-1578`) into `rim_overrides`. Whenever `resolve_rim_chord_vertex` returns `NotOnChord`, `fig11_split_cavity` skips ellipses (`stage0/mod.rs:1950`), `amendment-2` fold-revert (`mod.rs:2038-2085`, `nary.rs:754-774`) fires, or `settle_rim_chain_order` (`rim_chords.rs:1865-2027`) reverts an inversion, `coords[vi]` sits inside the ellipse at `frame.lift` (`stage0/mod.rs:1176`, `nary.rs:557`). To avoid rejecting those chord points, `validate_override` (`stage1_tessellate.rs:1190-1217`, called at `:1252,:1368`) accepts normalized radius deficits up to `rho_sagitta = 1.0 - (uni_step / 2.0).cos()` plus `rho_band`.

**How it departs from the paper.** `N27`'s Ellipse amendment documents uniform-slot merging (`uni_step * 1e-6`), not widening radial on-curve validation by the chord sagitta. Accepting inward off-ellipse overrides masks Stage-0 chord-lift reverts behind a Stage-1 curve guard instead of intersecting pre-discretization or preserving exact ellipse points.

**Remediation.** Retire `validate_override` and `rho_sagitta` under Roadmap `F5b` (`docs/yang_faithfulness_roadmap.md:312-314,333`) when per-face §4.1 CDT replaces `rim_overrides`, alongside `F2`/`F6` retiring Stage-0 off-curve reverts. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

**Amendment (2026-11-17, later): the circle arms widen the same way.** The ellipse widening is the twin of an older circle rule. The circle arc override check (`stage1_tessellate.rs:748-769`, `sagitta = radius·(1 − cos(uni_step/2))`) and the full-rim check (`:930-948`, `sagitta = radius·(1 − cos(π/n_e))`) accept an override whose radius is up to `sagitta + 1e-9·(1+radius)` INSIDE the circle, i.e. any point on the chord, not only points on the circle. Pinned by `tests_unit/boolean_functional.rs` `rim_override_accepts_chord_point_rejects_off_rim` (`6a1ee07a`). Same departure, same remediation (F5b), one entry. Found by the second read-only Gemini pass, checked here.

### N117 — Stage 0 clusters polygon coordinates within `band.min(1e-9 * scale)` pre-overlay and writes matched corners back into B

**Paper.** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:720-725`): "As our discretization method does not maintain coplanarity in triangle meshes because of floating-point error introduced in discretization, it may lead to incorrect Boolean operation results. Therefore, it is necessary to check coplanar planes and perform 2D Boolean operations before mesh discretizations."

**What the code does.** Prior to running `coplanar_overlay`, `cluster_frame_coords_rim_aware` (`stage0/frame.rs:877-935`) computes `band.min(1e-9 * scale)` from the caller's coplanar detection band (`stage0/mod.rs:652`, `stage0/nary.rs:355`) and greedily snaps polygon-loop `u` and `v` coordinates separately within `<= band` to their first-seen representative, excluding coordinates within `band` of `rim_excluded` (`C4b`/`C4c`). Callers remap `corners_a`/`corners_b`/`rim_a`/`rim_b` keys (`mod.rs:691-720`, `nary.rs:378-423`) and run `weld_shared_corners` (`mod.rs:744`, `nary.rs:409`) to overwrite matched `B` vertex coordinates in `vb` with `A`'s 3D bits so `B`'s non-overlay lateral faces remain conformal (`R0081`, `F0061`, `R0071`).

**How it departs from the paper.** §4.5.5 operates on exact shared B-Rep boundaries before discretization, not on greedy per-axis `f64` coordinate clustering (`~1e-9 * scale`, effective diagonal radius `√2 * band`) followed by mutating solid `B` vertex coordinates (`N54` refuted unguarded corner moves at the overlay seam).

**Remediation.** Re-adjudicate under Roadmap `F6` alongside `N25`/`N26` (`docs/yang_faithfulness_roadmap.md:354`), either keeping scale-clamped projection clustering as `PERMANENT` in `F7` or replacing it with exact pre-discretization boundary sharing. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

**Amendment (2026-11-17, later): the overlay-vertex rim snap is the same band.** After the overlay, both Stage-0 paths snap an overlay vertex onto a Stage-1 rim sample when their 2D frame coordinates are within `1e-9·scale` (`snap_eps2`: 1×1 `stage0/mod.rs:1021-1028`, used at `:1120`; n-ary `stage0/nary.rs:486-493`), so a vertex "essentially on" the rim takes the rim point's 3D bits instead of making a sliver against the lateral's exact rim. Same `1e-9·scale` band family as the pre-overlay clustering above, same departure (§4.5.5 shares exact boundaries by construction), same remediation (F6, F7). Found by the second read-only Gemini pass (n-ary half); the 1×1 half found here.

### N118 — 1×1 Stage 0 absorbs unminted `TAU_WORK`-band lift vertices into `CollapseGroups` for atomic fold-revert

**Paper.** §4.5.5 (`refs/text/yang2025_hybrid_boolean.txt:727-729`) and Fig. 16 (`:757-758`): "The overlapping part is replaced by a trimmed common planar surface, and identical meshes are generated for both models in this part. ... The common part and the other two parts share identical sampling points on their boundaries."

**What the code does.** In 1×1 Stage 0 (`stage0/mod.rs:1387-1493`), after grouping minted rim crossings, every `sub_floor_anchored` group (`g.len() > 1` or a singleton with non-empty `absorbable_sub_band_lifts`) queries `absorbable_sub_band_lifts` (`:207-253`). Using exact `RBig` arithmetic, the helper collects every overlay vertex that is unminted, not in `exclude` or `CollapseGroups`, and not a corner/rim anchor, within squared 2D distance `(TAU_WORK * (1 + uv_scale))^2` of the elected `target_vi`. Absorbed lifts copy `coords[target_vi]` and `host_line`, set `minted_mark[vi] = true`, and enroll in `CollapseGroups` so amendment-2 fold-revert (`:2052`) reverts the cluster atomically (`stage0/mesh_build.rs:1595,1615`). `stage0/nary.rs` omits this pass.

**How it departs from the paper.** Instead of producing one shared vertex per exact intersection before discretization, Stage 0 reconciles mixed minted/unminted `f64` producers post-overlay with a tolerance band (`TAU_WORK * (1 + uv_scale)`) and wires them into its Stage-0 fold-revert arm (`F0067`, `R0050`), asymmetrically omitted in `stage0/nary.rs`.

**Remediation.** Audit under Roadmap `F6` alongside `N26` (`docs/audits/delegated_readjudication/part_a.md:272`) after `F2` retires `stage0/reloc.rs` and `CollapseGroups` reverts (`R3a`), aligning `stage0/nary.rs` or requesting `F7` sign-off if a rounding-noise band stays. **State: OPEN** (found 2026-11-17: the matrix re-audit's out-of-scope list named it; drafted by a read-only Gemini pass, checked against the code here).

### N119 — Sub-resolution pleat cancellation drops opposite-winding twin triangles after the post-Stage-2 weld (`I6.6` / `cancel_subresolution_pleats`)

**Paper.** §4.2.3 (`refs/text/yang2025_hybrid_boolean.txt:510-516`): "Owing to the implicit point representations used in [Cherchi et al. 2022], we can directly map each intersection point back to both NURBS surfaces". The kept triangles go straight from the Cherchi 2022 classification to mesh updating (§4.4.1, `:557-562`); the paper deletes no kept triangle between them.

**What the code does.** In `boolean_once_timed`, after the post-Stage-2 weld (N120), the I6.5 wedge dedup (N114) and `flip_for_op`, the I6 non-manifold guard (`boolean.rs:2514`) first calls `cancel_subresolution_pleats` (`boolean.rs:366`, called at `:2529`). An exactly-two, OPPOSITE-winding pair of kept triangles welded onto one vertex triple is deleted (both triangles) when the triple's height above its longest edge is within `TAU_WORK·(1+scale)`, i.e. it has no `f64` area; any other coincident pair, or a pair with macroscopic height, stays a loud `NonManifoldInput`. Shipped always-on 2026-09-07 (`18878173`, spec `specs/yang_146_collapsed_wedge_dedup.md` §7): R0049 ERROR → CORRECT (an A-cone sliver and a B-plane sliver, apexes 4e-19 apart). §7.1 (2026-09-12) widened it to needles (R0019 op 2: 3.9e-4 long, 1.3e-18 high).

**How it departs from the paper.** The pleat exists only because Stage 2 rounds its implicit points to `f64` at `labeling/native.rs:515` (matrix 4.2-22) and the weld then merges the rounded twins. With the implicit points carried, the two slivers are distinct exact triangles of zero-measure contact, and nothing has to be cancelled. The cancellation is a post-classification triangle deletion keyed on a rounding band.

**Remediation.** Retire with N114 and N120: carry exact Stage-2 coordinates into §4.4.1 (F2), classify after the update (F1, N80), and adjudicate what remains of the `f64` reconciliation at F7. Fire count on today's corpus not measured; the customers are R0049 and R0019 (spec §7, §7.1). **State: OPEN** (found 2026-11-17: the second read-only Gemini pass named it out of scope; checked against the code and spec here).

### N120 — Post-Stage-2 near-welds `KV10` (all-planar pairs) and `KV15` (planar-only vertices of mixed pairs) at `TAU_WORK·(1+scale)`

**Paper.** §4.2.3 (`refs/text/yang2025_hybrid_boolean.txt:510-516`): intersection points keep their implicit representation and are mapped back to both surfaces directly. The paper has no vertex weld between the mesh Boolean and the mesh update; §4.3 (`:535-536`) removes a point only "if it is too close to another point on the same loop", during optimization.

**What the code does.** `boolean_once_timed` welds the arrangement's vertices before `keep_set` (`boolean.rs:2218`). When every face of both operands is affine (`all_planar`, `boolean.rs:1982`), PR-KV10 (`9f0da4ab`, 2026-06-12; comment `:1850-1880`) clusters vertices within `TAU_WORK·(1+|coord|)` by a quantized grid plus an exact per-pair check and welds each cluster to its lowest index. Otherwise the weld is bit-exact (`:2043`), and KV15 (`846515a5`, 2026-07-10; `:2059-2096`, `boolean/provenance.rs:137` `kv15_curved_touch`, `:173` `kv15_near_weld_pass`; spec `specs/kv15_mixed_operand_planar_near_weld.md`) near-welds at the same band each vertex whose every incident input face is planar. PR-6, the third weld in this block (`:2099`), is ledgered under N103; `weld_lpi_pencils` (`:2214`) under N70.

**How it departs from the paper.** Both welds reconcile the `f64` rounding of implicit points at `labeling/native.rs:515` (matrix 4.2-22): an oblique planar solid's same-face triangles span femto-different exact planes, so the arrangement mints several points ~1e-16·scale apart for one junction, and the rounded copies would chain into sliver fans. The paper never meets those twins, because it keeps the implicit points. The band (`TAU_WORK·(1+scale)`) is a rounding tolerance applied to geometry, not a §4.3 same-loop removal at `d_p`.

**Remediation.** Retire by carrying exact coordinates across the Stage-2 boundary (the parameter-domain substrate, F5a → F2's §4.4.1 update reads them), with the matrix 4.2-22 row as the target; adjudicate any residue at F7. The weld feeds N114 and N119, which retire with it. **State: OPEN** (found 2026-11-17: matrix §4.4 "Code with no paper row" and the second read-only Gemini pass; checked against the code here).

### N121 — PR-KV9 collapses ellipse-junction vertices that landed on the same exact `f64` point

**Paper.** §4.3 (`refs/text/yang2025_hybrid_boolean.txt:535-536`): "During optimization, we remove a point if it is too close to another point on the same loop." §4.4.1 Fig. 11(b) (`:562`) merges a split-edge endpoint too close to `q` inside the patch CDT.

**What the code does.** In Stage-4 relocation (`stage4_correct.rs:4552-4639`, from PR-KV9 `8fb8733f`, 2026-06-12), every vertex the ellipse-junction arm placed (`vert_ell_junction`) is bucketed by its exact `f64` bits; each bucket of two or more is edge-collapsed onto its lowest index (`collapse_vertex_scoped_with_bounds`), dropping the slivers between them. Near a tangency-grade curve crossing the two chord polylines intersect several times, so several arrangement vertices relocate to ONE junction. Only bit-identical positions merge; there is no tolerance band. `YANG_KV9_TWIN_PROBE` reports junction points also occupied by a vertex another arm placed (P0020), which this population never sees.

**How it departs from the paper.** The removal is §4.3's same-point removal in spirit, but it runs on the relocated mesh across loops and by junction-arm membership, not on one loop during optimization, and it exists because one curve crossing produced several mesh crossings (a Stage-1 resolution artifact §4.5.2 would refine away). It also edits the mesh by collapse, where §4.4.1 rebuilds the patch by CDT.

**Remediation.** F2 (§4.4.1 per-patch CDT update takes the junction as one constrained point) and F3 (§4.5.2 refinement where one crossing meets the chords several times). **State: RESOLVED 2026-11-28** — the collapse is deleted, see the amendment (found 2026-11-17: matrix §4.4 "Code with no paper row" and the second read-only Gemini pass).

**Amendment (2026-11-28): the collapse is RETIRED** (roadmap F2, sub-step
split; spec `specs/yang_f2_fig11b_cdt_input_merge.md` §8.11).

- **What it took.** 8 vertices on the corpus, in three cases, and 30 over
  the rotation sweep (`pass-took`, `YANG_FIG11B_CENSUS`, at `885d8344`).
  - F0058 (2) and F0060 (2): the two copies of a POINT pinch. The Stage-4
    entry split (`split_pinch_vertices`, meant for line pinches) also
    separated every vertex whose star is two closed fans; the junction arm
    relocated both copies to one point, this pass collapsed them back into
    one vertex, and the (4a2) split separated them again.
  - F0059 (4, two runs of 2): two pairs of junction vertices at
    bit-identical positions that no mesh edge joins.
- **What replaces it.** Nothing new. The entry call separates the vertices
  of a line pinch only (a vertex is split there only when one of its edges
  holds four triangles), so the first population is never made; the second
  is one same-point class since the classes read the intersection loop
  (N55).
- **Measured with the pass off in one binary first** (a temporary switch,
  deleted): collapse off alone, F0058 turns into an ERROR (kernel-v2
  `NonManifoldVertex` at the pinch: the entry copies reach the output as
  one vertex) and no other corpus or sweep line moves; with the entry call
  restricted as well, yang-rs passes in full and the corpus
  `results.json` is byte-identical.
- **On the landed code:** yang-rs 1,546 passed (1 new); corpus 360C / 0W /
  9E / 5EE / 0T with `results.json` byte-identical; rotation sweep 1,383 OK /
  103 ERR / 10 DIFF, one line moving: F0060 under motion 2 turns from a
  quiet three bodies for four into a loud `LocalRefinementRequired`, as its
  other three motions already are. That motion's pinch is not handed over
  as a chain of four-triangle edges, and the entry call's vertex-fan split
  had separated part of it (4 copies, now 1); the ruled answer is four
  bodies, so the quiet line was a wrong count (customer: a line pinch moved
  rigidly, kernel 1.0 gate 3.7).
  Prospector seed 6 189C / 9E / 2T with no document moving; WASM rebuilt;
  rewrite tier and always-on harness (689 passed) green.
- **Pin:** `tests_unit::m4_substitute::the_entry_call_leaves_a_point_pinch_to_the_late_call`.
- **Answered since.** Vertices at one position that no mesh edge joins are
  one same-point class when one intersection loop holds both (N55,
  2026-11-28); the N47 weld that took them is deleted.

### N122 — the §4.4.1 domain chart's seams, degenerate edges and Delaunay metric

**Paper.** §4.4.1 (`refs/text/yang2025_hybrid_boolean.txt:557-563`): the
trimmed patch is triangulated by CDT "totally ... in the parametric domain",
which "maps boundary curves to boundary curves". The paper's surfaces are
NURBS faces from CAD models; a closed face's seam and a cone's apex or a
sphere's pole are edges of its rectangular domain and part of its loop.

**What the code does.** `stage4_patch_chart::domain_chart` (F2, spec
`specs/yang_f2_patch_chart.md`) charts a patch on its surface's
`ParamSurface` domain from the patch's own triangles (developed onto the
universal cover; the period lattice, covered degenerate points and cycle
windings choose DISC, U-BAND, V-BAND, CAP, ZONE or WHOLE). Our faces carry no
seam or degenerate edge, so it supplies them: (1) a patch that wraps a period
is cut along a SEAM it chooses — the shortest chart segment between the two
encircling cycles clear of every cycle (bands), the iso-line from the
nearest clear cycle vertex to the degenerate line (caps), a meridian
through no vertex (zones), or, for a torus with holes in it, one circle of
each family through no vertex and across no cycle edge, the four sides of
the whole domain rectangle (whole; spec §8); iso-line seams are subdivided
to half the d(T) budget at their midpoints, interior vertices lying exactly
on a seam become seam vertices; (2) a cone apex or sphere pole inside the patch is a
DEGENERATE EDGE of the polygon, split into pieces of at most π/2 in u, every
copy mapped to one mesh vertex (the old one on the point, else a new one);
a CDT triangle with two corners on it has two identical 3D corners and is
dropped, and a corner on it takes another corner's u for d(T); (3) the CDT's
Delaunay criterion runs in the chart scaled per axis by |s_u| and |s_v| at
the polygon centre. An interior vertex inside the polygon on no copy
(relocated past the curve) is removed — §4.4.1's near-curve removal, not a
deviation. It is the chart of every patch the §4.4.1 update rebuilds, on
every surface (`rebuild_patch_update`, F2 increment 3, 2026-11-20), and of
N106's coincident-simplex re-plan (`rebuild_patch_domain_separating`): one
surface point per coincident simplex at its chart centroid or midpoint, on
the copy inside the polygon. A rebuild over the d(T) budget is retried with a
grid of interior surface points at the replaced triangles' arc scale along
the axes the surface curves in (N106's seeded retry, now on every surface);
an affine surface carries no interior vertex. The chain decimation's
whole-patch fallback runs on it too (2026-11-20, N81), and so do the fan
rebuilds — the decimation's fans and the update's chain-fold fan
(`rebuild_fan_domain`, 2026-12-05). `SurfaceChart` still charts the
construct pass.

**How it departs from the paper.** None of the three is in the paper; each
stands in for a seam or degenerate edge the paper's input face already has.
Where the seam runs and how the degenerate edge is split change the
triangulation, not the topology (the boundary postcondition holds either
way), and the d(T) gate certifies every triangle.

**Remediation.** Faces that carry their seams and degenerate edges (a B-Rep
face loop with seam and degenerate edges, D14 / F5b's Stage 1 on the
interface) make the cut and the degenerate edge inputs rather than choices;
the scaled metric goes with N106's d(T) remediation. Not refused: a patch
whose apex or pole lies ON a cycle (`DegenerateOnCycle`) and a torus with
holes that leave no circle of one family clear (`NoSeam`) keep their
triangles, named in the census. **State: OPEN** (2026-11-18, F2 increment 2;
2026-11-20, increment 3: one chart for the update, corpus held with no
category move — 16,345 domain charts, cone patches rebuilt 2,357 → 2,519,
torus 7 → 20; spec §6. 2026-12-05: a torus with holes in it charts as its
whole domain — C0065's patch, the corpus's one chart refusal, is charted and
then refused by the d(T) budget (N106); corpus `results.json` and all 1,870
rotation-sweep lines identical; spec §8. 2026-12-05: the fan rebuilds run
on the domain chart — corpus `results.json` identical, no rotation-sweep
status moving (26 lines differ in `hash`); a fan whose polygon has no area
is refused and its patch rebuilt whole; a sphere patch's fans rebuild like
any other's; spec §9).
