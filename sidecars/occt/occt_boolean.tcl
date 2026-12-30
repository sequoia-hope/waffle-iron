# occt_boolean.tcl — the body of the OCCT parity oracle (kernel 1.0 gate 1.4).
#
# Run by the occt_boolean host (occt_boolean.cpp) inside OCCT's Draw Test
# Harness, batch mode. Reads two STEP operands (and optionally OUR result),
# runs ONE boolean through OCCT, and writes one JSON object describing every
# shape involved to the descriptor the host reserved for it.
#
# Inputs (environment, set by the host):
#   OCCT_BOOLEAN_OP      union | cut | intersect
#   OCCT_BOOLEAN_A / _B  operand STEP files (A is the target, B the tool)
#   OCCT_BOOLEAN_OURS    optional: the result of the kernel under test, as STEP
#   OCCT_BOOLEAN_OUT_FD  descriptor that receives the JSON object
#   OCCT_BOOLEAN_EVIDENCE  optional: also measure how far each result's
#                        vertices lie from the other's boundary, and estimate
#                        the operands' overlap by point classification
#   OCCT_BOOLEAN_LATTICE optional: points per axis of that estimate (20)
#   OCCT_BOOLEAN_EPS     optional: relative accuracy asked of the adaptive
#                        volume/area integration (default 1e-9)
#
# Draw commands used (sidecars/occt/README.md has the table):
#   testreadstep  the STEP reader (one shape per file)
#   bfuse / bcut / bcommon   OCCT's Boolean Operations, default options
#   checkshape    the shape checker (BRepCheck_Analyzer)
#   vprops / sprops   global properties (BRepGProp), adaptive; `-full` prints
#                 all 17 digits (without it Draw prints 6)
#   nbshapes      sub-shape counts
#   explode + mksurface + dump   each face's underlying surface: its class
#                 and its geometry (origin, axis, radii)
#   unifysamedom  ShapeUpgrade_UnifySameDomain — merges faces that lie on one
#                 surface, so the face census does not depend on where a
#                 kernel happens to split a surface into faces. It changes
#                 its input, so it only ever sees a deep copy
#   tcopy         a deep copy of a shape (BRepBuilderAPI_Copy). The boolean
#                 runs on the operands as read; every measure of an operand
#                 is taken on a copy
#   tolerance     the largest tolerance on the shape
#   distmini + dval   minimum distance between a vertex and a shell
#                 (BRepExtrema_DistShapeShape)
#   bounding      a shape's bounding box
#   point + bclassify   a point against a solid: IN, OUT or ON
#                 (BRepClass3d_SolidClassifier)
#
# Lengths are OCCT's model unit (millimetres: OCCT converts a STEP file to mm
# on reading and the kernel's export is in mm already); the object says so in
# `length_unit` and the Rust wrapper converts to the kernel's metres.

pload -DrawPlugin MODELING XSDRAW STEP

set ::eps 1e-9
if {[info exists ::env(OCCT_BOOLEAN_EPS)]} { set ::eps $::env(OCCT_BOOLEAN_EPS) }

# A Draw variable IS the Tcl variable of the same name: a Draw command sees
# only the shapes visible in the scope it is called from, and a shape made
# inside a proc dies when the proc returns. Every Draw command therefore runs
# at global scope, through this.
proc g {args} { uplevel #0 $args }

proc jstr {s} {
    set s [string map [list "\\" "\\\\" "\"" "\\\"" "\n" "\\n" "\r" "\\r" "\t" "\\t"] $s]
    # Any other control character becomes a space: the text is diagnostic.
    regsub -all {[\x00-\x1f]} $s " " s
    return "\"$s\""
}

proc jnum {x} {
    if {[string is double -strict $x] && ![regexp -nocase {inf|nan} $x]} {
        return [format %.17g $x]
    }
    return null
}

proc jbool {b} { expr {$b ? "true" : "false"} }

# `Mass : <value>` and, when the integration was adaptive, its own estimate
# of the relative error.
proc props {cmd name} {
    set mass ""
    set err ""
    if {[catch {g $cmd $name $::eps -full} txt]} { set txt "" }
    regexp {Mass\s*:\s*(\S+)} $txt -> mass
    regexp {Relative error of mass computation\s*:\s*(\S+)} $txt -> err
    if {![string is double -strict $mass]} {
        # The adaptive integration gave nothing: fall back to the fixed-order one.
        set err ""
        if {[catch {g $cmd $name -full} txt]} { set txt "" }
        regexp {Mass\s*:\s*(\S+)} $txt -> mass
    }
    return [list $mass $err]
}

# ── Vectors ────────────────────────────────────────────────────────────────
proc vdot {a b} {
    lassign $a ax ay az
    lassign $b bx by bz
    expr {$ax * $bx + $ay * $by + $az * $bz}
}
proc vsub {a b} {
    lassign $a ax ay az
    lassign $b bx by bz
    list [expr {$ax - $bx}] [expr {$ay - $by}] [expr {$az - $bz}]
}
proc vadd_scaled {a k b} {
    lassign $a ax ay az
    lassign $b bx by bz
    list [expr {$ax + $k * $bx}] [expr {$ay + $k * $by}] [expr {$az + $k * $bz}]
}
proc vcross {a b} {
    lassign $a ax ay az
    lassign $b bx by bz
    list [expr {$ay * $bz - $az * $by}] [expr {$az * $bx - $ax * $bz}] [expr {$ax * $by - $ay * $bx}]
}
proc vnorm {a} { expr {sqrt([vdot $a $a])} }

# The surface under a face: `{class occt_class geometry}`. `geometry` is what
# identifies an elementary surface in space, read from Draw's `dump` (15
# digits): plane {normal offset}, cylinder {axis point radius}, cone {axis
# apex |half-angle|}, sphere {centre radius}, torus {axis centre R r}; empty
# for anything else. A RectangularTrimmedSurface (the STEP reader wraps a
# surface in one when it adjusts a face) counts as the surface it trims.
proc surface_of {face} {
    if {[catch {g mksurface occt_srf $face}]} { return [list other NoSurface {}] }
    if {[catch {g dump occt_srf} txt]} { return [list other NoDump {}] }
    set kind ""
    set origin {}
    set axis {}
    set radius ""
    set angle ""
    set radii {}
    foreach line [split $txt "\n"] {
        set line [string trim $line]
        if {$line eq "" || [string match "\\**" $line]} { continue }
        if {$kind eq "" || $kind eq "RectangularTrimmedSurface"} {
            # The class name is a bare word on its own line.
            if {[regexp {^[A-Za-z]+$} $line]} { set kind $line }
            continue
        }
        if {[regexp {^(Origin|Center)\s*:\s*(.*)$} $line -> _ rest]} {
            set origin [split [string map {" " ""} $rest] ,]
        } elseif {[regexp {^Axis\s*:\s*(.*)$} $line -> rest]} {
            set axis [split [string map {" " ""} $rest] ,]
        } elseif {[regexp {^Radius\s*:\s*(\S+)} $line -> r]} {
            set radius $r
        } elseif {[regexp {^Angle\s*:\s*(\S+)} $line -> r]} {
            set angle $r
        } elseif {[regexp {^Radii\s*:\s*(\S+)\s+(\S+)} $line -> r1 r2]} {
            set radii [list $r1 $r2]
        }
    }
    set have_frame [expr {[llength $origin] == 3 && [llength $axis] == 3}]
    switch -- $kind {
        Plane {
            if {!$have_frame} { return [list other $kind {}] }
            return [list plane $kind [list $axis [vdot $axis $origin]]]
        }
        CylindricalSurface {
            if {!$have_frame || $radius eq ""} { return [list other $kind {}] }
            return [list cylinder $kind [list $axis $origin $radius]]
        }
        ConicalSurface {
            if {!$have_frame || $radius eq "" || $angle eq "" || abs(sin($angle)) < 1e-12} {
                return [list other $kind {}]
            }
            # The reference circle of radius R at `origin` closes at the apex,
            # R·cot(angle) back along the axis.
            set apex [vadd_scaled $origin [expr {-$radius * cos($angle) / sin($angle)}] $axis]
            return [list cone $kind [list $axis $apex [expr {abs($angle)}]]]
        }
        SphericalSurface {
            if {[llength $origin] != 3 || $radius eq ""} { return [list other $kind {}] }
            return [list sphere $kind [list $origin $radius]]
        }
        ToroidalSurface {
            if {!$have_frame || [llength $radii] != 2} { return [list other $kind {}] }
            return [list torus $kind [list $axis $origin {*}$radii]]
        }
        default { return [list other $kind {}] }
    }
}

# Two geometries of one class describe the same surface in space. Lengths
# match within 1e-6 model units plus 1e-9 of the coordinates involved,
# directions within 1e-7 rad, an axis or a normal up to its sign.
proc same_surface {cls a b} {
    set dtol 1e-7
    switch -- $cls {
        plane {
            lassign $a n1 d1
            lassign $b n2 d2
            if {[vnorm [vcross $n1 $n2]] > $dtol} { return 0 }
            set s [expr {[vdot $n1 $n2] < 0 ? -1.0 : 1.0}]
            set ltol [expr {1e-6 + 1e-9 * (abs($d1) + abs($d2))}]
            return [expr {abs($d1 - $s * $d2) <= $ltol}]
        }
        cylinder {
            lassign $a x1 p1 r1
            lassign $b x2 p2 r2
            if {[vnorm [vcross $x1 $x2]] > $dtol} { return 0 }
            set ltol [expr {1e-6 + 1e-9 * ([vnorm $p1] + [vnorm $p2] + $r1 + $r2)}]
            if {abs($r1 - $r2) > $ltol} { return 0 }
            # p2's distance from axis 1.
            set w [vsub $p2 $p1]
            set off [vadd_scaled $w [expr {-[vdot $w $x1]}] $x1]
            return [expr {[vnorm $off] <= $ltol}]
        }
        cone {
            lassign $a x1 p1 h1
            lassign $b x2 p2 h2
            if {[vnorm [vcross $x1 $x2]] > $dtol || abs($h1 - $h2) > $dtol} { return 0 }
            set ltol [expr {1e-6 + 1e-9 * ([vnorm $p1] + [vnorm $p2])}]
            return [expr {[vnorm [vsub $p1 $p2]] <= $ltol}]
        }
        sphere {
            lassign $a p1 r1
            lassign $b p2 r2
            set ltol [expr {1e-6 + 1e-9 * ([vnorm $p1] + [vnorm $p2] + $r1 + $r2)}]
            return [expr {abs($r1 - $r2) <= $ltol && [vnorm [vsub $p1 $p2]] <= $ltol}]
        }
        torus {
            lassign $a x1 p1 R1 q1
            lassign $b x2 p2 R2 q2
            if {[vnorm [vcross $x1 $x2]] > $dtol} { return 0 }
            set ltol [expr {1e-6 + 1e-9 * ([vnorm $p1] + [vnorm $p2] + $R1 + $R2)}]
            return [expr {abs($R1 - $R2) <= $ltol && abs($q1 - $q2) <= $ltol
                          && [vnorm [vsub $p1 $p2]] <= $ltol}]
        }
    }
    return 0
}

proc census_json {counts} {
    set parts {}
    foreach k {plane cylinder cone sphere torus other} {
        lappend parts "\"$k\":[dict get $counts $k]"
    }
    return "{[join $parts ,]}"
}

proc zero_census {} {
    return [dict create plane 0 cylinder 0 cone 0 sphere 0 torus 0 other 0]
}

# Face census of a shape: faces per surface type, optionally the area per
# type, the OCCT class names that landed in `other`, and the number of
# DISTINCT surfaces per type — faces that lie on one surface in space count
# once, however a kernel split that surface into faces (an `other` face is
# its own surface: it has no geometry to compare).
proc face_census {name with_area} {
    set counts [zero_census]
    set areas [zero_census]
    set surfaces [zero_census]
    set seen [dict create plane {} cylinder {} cone {} sphere {} torus {}]
    set area_ok 1
    set others [dict create]
    foreach f [g explode $name f] {
        lassign [surface_of $f] cls kind geom
        dict incr counts $cls
        if {$cls eq "other"} {
            dict incr others $kind
            dict incr surfaces other
        } else {
            set known 0
            foreach prior [dict get $seen $cls] {
                if {[same_surface $cls $prior $geom]} { set known 1; break }
            }
            if {!$known} {
                dict lappend seen $cls $geom
                dict incr surfaces $cls
            }
        }
        if {$with_area} {
            lassign [props sprops $f] a _
            if {[string is double -strict $a]} {
                dict set areas $cls [expr {[dict get $areas $cls] + $a}]
            } else {
                set area_ok 0
            }
        }
    }
    return [list $counts $areas $area_ok $others $surfaces]
}

# Everything the oracle reports about one shape, as a JSON object; `null`
# when the Draw variable holds no shape.
proc measure {name} {
    if {[catch {g nbshapes $name} nb] || $nb eq ""} { return null }
    set fields {}
    foreach {key label} {vertices VERTEX edges EDGE wires WIRE faces FACE shells SHELL solids SOLID} {
        set n 0
        regexp "$label\\s*:\\s*(\\d+)" $nb -> n
        lappend fields "\"$key\":$n"
    }

    if {[catch {g checkshape $name} chk]} { set chk "checkshape raised: $chk" }
    set valid [string match "*seems to be valid*" $chk]
    lappend fields "\"valid\":[jbool $valid]"
    lappend fields "\"check\":[jstr [string range [string trim $chk] 0 400]]"

    lassign [props vprops $name] vol vol_err
    lassign [props sprops $name] area area_err
    lappend fields "\"volume\":[jnum $vol]" "\"volume_rel_err\":[jnum $vol_err]"
    lappend fields "\"area\":[jnum $area]" "\"area_rel_err\":[jnum $area_err]"

    set tol ""
    if {![catch {g tolerance $name} ttxt]} { regexp {Tolerance MAX=(\S+)} $ttxt -> tol }
    lappend fields "\"max_tolerance\":[jnum $tol]"

    lassign [face_census $name 1] counts areas area_ok others surfaces
    lappend fields "\"faces_by_type\":[census_json $counts]"
    lappend fields "\"surfaces_by_type\":[census_json $surfaces]"
    if {$area_ok} {
        set parts {}
        foreach k {plane cylinder cone sphere torus other} {
            lappend parts "\"$k\":[jnum [dict get $areas $k]]"
        }
        lappend fields "\"area_by_type\":{[join $parts ,]}"
    } else {
        lappend fields "\"area_by_type\":null"
    }
    set parts {}
    dict for {k n} $others { lappend parts "[jstr $k]:$n" }
    lappend fields "\"other_surface_classes\":{[join $parts ,]}"

    # Faces merged per underlying surface — on a deep copy: `unifysamedom`
    # leaves its input changed (a boolean run on a shape it has seen can come
    # out different, and invalid), and nothing else here may see that.
    set unified null
    set umsg ""
    if {[catch {g tcopy $name occt_unify_in}] == 0
        && [catch {g unifysamedom occt_unified occt_unify_in} umsg] == 0
        && ![catch {g nbshapes occt_unified} unb] && $unb ne ""} {
        lassign [face_census occt_unified 0] ucounts _ _ _ _
        set unified [census_json $ucounts]
    }
    lappend fields "\"unified_faces_by_type\":$unified"
    return "{[join $fields ,]}"
}

# The largest distance from a vertex of `from` to the boundary of `to`, as a
# JSON object. The boundary is `to`'s shells: against a solid, Draw's
# `distmini` reads 0 for every point inside it.
proc vertex_distance {from to} {
    set shells [g explode $to sh]
    set n 0
    set unmeasured 0
    set max ""
    foreach v [g explode $from v] {
        incr n
        set best ""
        foreach sh $shells {
            if {[catch {g distmini occt_dd $v $sh}] || [catch {g dval occt_dd_val} d]
                || ![string is double -strict $d]} {
                set best ""
                break
            }
            if {$best eq "" || $d < $best} { set best $d }
        }
        if {$best eq ""} {
            incr unmeasured
        } elseif {$max eq "" || $best > $max} {
            set max $best
        }
    }
    return "{\"vertices\":$n,\"shells\":[llength $shells],\"unmeasured\":$unmeasured,\"max\":[jnum $max]}"
}

# A point against a solid, by OCCT's point classifier: in, out or on.
proc classify {name x y z} {
    g point occt_pt $x $y $z
    if {[catch {g bclassify $name occt_pt} t]} { return failed }
    if {[string match "*IN shape*" $t]} { return in }
    if {[string match "*OUT of shape*" $t]} { return out }
    if {[string match "*ON shape*" $t]} { return on }
    return failed
}

# The volume the two operands share, estimated WITHOUT a boolean: a lattice
# of n³ cell-centre points over the intersection of the operands' bounding
# boxes, each classified against both solids. A third measurement, taken by
# other means than either kernel's boolean: V(A ∪ B) = V(A) + V(B) − V(A ∩ B)
# and V(A − B) = V(A) − V(A ∩ B) say which of two results it sides with. Its
# resolution is one cell; it settles a gross difference, not a fine one.
proc overlap_lattice {a b n} {
    if {[catch {g bounding $a} ta] || [catch {g bounding $b} tb]} { return null }
    set ba [lrange $ta 0 5]
    set bb [lrange $tb 0 5]
    foreach v [concat $ba $bb] {
        if {![string is double -strict $v]} { return null }
    }
    set lo {}
    set hi {}
    for {set c 0} {$c < 3} {incr c} {
        lappend lo [expr {max([lindex $ba $c], [lindex $bb $c])}]
        lappend hi [expr {min([lindex $ba [expr {$c + 3}]], [lindex $bb [expr {$c + 3}]])}]
    }
    lassign $lo x0 y0 z0
    lassign $hi x1 y1 z1
    set counts [dict create both 0 a_only 0 b_only 0 neither 0 on 0 failed 0]
    set points 0
    set box 0.0
    if {$x1 > $x0 && $y1 > $y0 && $z1 > $z0} {
        set box [expr {($x1 - $x0) * ($y1 - $y0) * ($z1 - $z0)}]
        for {set i 0} {$i < $n} {incr i} {
            set x [expr {$x0 + ($x1 - $x0) * ($i + 0.5) / $n}]
            for {set j 0} {$j < $n} {incr j} {
                set y [expr {$y0 + ($y1 - $y0) * ($j + 0.5) / $n}]
                for {set k 0} {$k < $n} {incr k} {
                    set z [expr {$z0 + ($z1 - $z0) * ($k + 0.5) / $n}]
                    incr points
                    set ca [classify $a $x $y $z]
                    set cb [classify $b $x $y $z]
                    if {$ca eq "failed" || $cb eq "failed"} {
                        dict incr counts failed
                    } elseif {$ca eq "on" || $cb eq "on"} {
                        dict incr counts on
                    } elseif {$ca eq "in" && $cb eq "in"} {
                        dict incr counts both
                    } elseif {$ca eq "in"} {
                        dict incr counts a_only
                    } elseif {$cb eq "in"} {
                        dict incr counts b_only
                    } else {
                        dict incr counts neither
                    }
                }
            }
        }
    }
    set vol 0.0
    if {$points > 0} { set vol [expr {$box * [dict get $counts both] / double($points)}] }
    set parts [list "\"per_axis\":$n" "\"points\":$points" "\"box_volume\":[jnum $box]" "\"volume\":[jnum $vol]"]
    foreach k {both a_only b_only neither on failed} {
        lappend parts "\"$k\":[dict get $counts $k]"
    }
    return "{[join $parts ,]}"
}

proc read_step {file name} {
    if {[catch {g testreadstep $file $name} msg]} { return [list 0 $msg] }
    if {[catch {g nbshapes $name} nb] || $nb eq ""} { return [list 0 $msg] }
    return [list 1 $msg]
}

proc shape_or_read_error {file name} {
    lassign [read_step $file $name] ok msg
    if {!$ok} {
        return "{\"read_ok\":false,\"read_message\":[jstr [string range [string trim $msg] 0 400]],\"measures\":null}"
    }
    return "{\"read_ok\":true,\"read_message\":\"\",\"measures\":[measure $name]}"
}

# An operand: read into `name`, which only the boolean ever touches, and
# measured on a deep copy `${name}_m`. Measuring must not be able to change
# what the boolean is given, and the boolean (which may raise its inputs'
# tolerances) must not be able to change what the evidence reads.
proc operand_or_read_error {file name} {
    lassign [read_step $file $name] ok msg
    if {$ok && [catch {g tcopy $name ${name}_m} cmsg]} {
        set ok 0
        set msg "tcopy failed: $cmsg"
    }
    if {!$ok} {
        return "{\"read_ok\":false,\"read_message\":[jstr [string range [string trim $msg] 0 400]],\"measures\":null}"
    }
    return "{\"read_ok\":true,\"read_message\":\"\",\"measures\":[measure ${name}_m]}"
}

set op $::env(OCCT_BOOLEAN_OP)
set out [open "/dev/fd/$::env(OCCT_BOOLEAN_OUT_FD)" w]

set version ""
if {![catch {g dversion} dv]} { regexp {Open CASCADE Technology (\S+)} $dv -> version }

set ja [operand_or_read_error $::env(OCCT_BOOLEAN_A) occt_a]
set jb [operand_or_read_error $::env(OCCT_BOOLEAN_B) occt_b]

# The boolean. Draw's commands return their report as text and leave the
# result variable unset when the algorithm failed; an alert is a line that
# starts with `Error:` or `Warning:`.
set attempted 0
set messages ""
set raised 0
set jresult null
if {![catch {g nbshapes occt_a} na] && $na ne "" && ![catch {g nbshapes occt_b} nbb] && $nbb ne ""} {
    set attempted 1
    set cmd [dict get {union bfuse cut bcut intersect bcommon} $op]
    set raised [catch {g $cmd occt_r occt_a occt_b} messages]
    set jresult [measure occt_r]
}
set has_errors [expr {$attempted && ($raised || [regexp -line {^\s*Error} $messages] || $jresult eq "null")}]
set has_warnings [regexp -line {^\s*Warning} $messages]

set jours null
if {[info exists ::env(OCCT_BOOLEAN_OURS)]} {
    set jours [shape_or_read_error $::env(OCCT_BOOLEAN_OURS) occt_ours]
}

# On request, evidence for whoever reads a row where the results differ.
#
# How far each result's vertices lie from the other result's boundary. The
# kernel's vertices are exact points of its result (the sample points of a
# sampled intersection curve included), so `ours_to_result` reads at the
# precision of the geometry; `result_to_ours` is limited by how the kernel's
# edges were written (a polyline edge trims its faces by chords). A vertex
# the STEP reader adds where an edge crosses a seam lies on such a chord, and
# OCCT's result reaches a point only to within its own tolerance.
#
# And the operands' overlap by point classification (see overlap_lattice).
set jvd null
set jlat null
if {[info exists ::env(OCCT_BOOLEAN_EVIDENCE)]} {
    if {![catch {g nbshapes occt_r} nr] && $nr ne ""
        && ![catch {g nbshapes occt_ours} no] && $no ne ""} {
        set jvd "{\"ours_to_result\":[vertex_distance occt_ours occt_r],\"result_to_ours\":[vertex_distance occt_r occt_ours]}"
    }
    if {$attempted} {
        set per_axis 20
        if {[info exists ::env(OCCT_BOOLEAN_LATTICE)]} { set per_axis $::env(OCCT_BOOLEAN_LATTICE) }
        set jlat [overlap_lattice occt_a_m occt_b_m $per_axis]
    }
}

puts $out "{\"occt_version\":[jstr $version],\"length_unit\":\"mm\",\"integration_eps\":[jnum $::eps],\"op\":[jstr $op],\"a\":$ja,\"b\":$jb,\"boolean\":{\"attempted\":[jbool $attempted],\"has_errors\":[jbool $has_errors],\"has_warnings\":[jbool $has_warnings],\"messages\":[jstr [string range [string trim $messages] 0 2000]]},\"result\":$jresult,\"ours\":$jours,\"vertex_distance\":$jvd,\"overlap_lattice\":$jlat}"
close $out
exit 0
