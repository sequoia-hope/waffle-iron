# Where do two results' trims of one face differ, and whose edge is on the
# operands there?
#
#   ADJ_KFACE=16 ADJ_OFACE=16 ADJ_M=64 run.sh face_strip.tcl <op> <a> <b> <ours>
#
# ADJ_KFACE and ADJ_OFACE are the numbers `faces.tcl` gives the face in the
# kernel's result as read (K) and in OCCT's result (O): two faces on one
# surface whose areas differ. Two trims of one surface differ in area by
# the strips between their boundaries. A face is trimmed by each edge's
# curve ON THE FACE'S SURFACE (its 2D curve there), which is what the area
# integrates; the edge's 3D curve is a second statement of the same edge,
# and the edge's tolerance is what the two may differ by. So for every edge
# of each face, at ADJ_M + 1 parameters:
#   - the point of the curve on the surface is measured against the OTHER
#     result's face: a point of one trim outside the other trim is as far
#     from that face as the strip is wide there, and the sum of width x
#     length along the edge is the area of its strip;
#   - the point of the 3D curve is measured against the point of the curve
#     on the surface (how far the edge's two statements are apart), and
#     against the boundary of operand A and of operand B as read: an edge
#     the boolean made lies on both, an edge an operand brought on its own.
# Per edge: its length, the widest strip, the strip's area, how far its two
# curves are apart, and the 3D curve's largest distance from each operand.
# Edges with no strip (narrower than ADJ_MIN mm everywhere, default 1e-6)
# are counted, not listed. Then the totals: the area of O's face outside
# K's, of K's outside O's, and their difference, to hold against the
# difference of the two areas.
proc dist_to {shapes} {
    set best ""
    foreach sh $shapes {
        if {[catch {g distmini adj_dd adj_v $sh}]} { continue }
        set d [g dval adj_dd_val]
        if {$best eq "" || $d < $best} { set best $d }
    }
    return [expr {$best eq "" ? 0.0 : $best}]
}
proc strips {face other tag m dmin} {
    set sa [g explode sa sh]
    set sb [g explode sb sh]
    g mksurface adj_s $face
    set total 0.0; set quiet 0; set i 0; set no2d 0
    foreach e [g explode $face e] {
        incr i
        if {[catch {g mkcurve adj_c $e}]} { continue }
        if {![regexp {Parameters\s*:\s*(\S+)\s+(\S+)} [g dump adj_c] -> u0 u1]} { continue }
        set has2d [expr {![catch {g mk2dcurve adj_p $e $face}]}]
        if {!$has2d} { incr no2d }
        set len 0.0; set area 0.0; set wide 0.0; set offa 0.0; set offb 0.0; set apart 0.0; set at {}
        set prev {}; set dprev 0.0
        for {set j 0} {$j <= $m} {incr j} {
            set u [expr {$u0 + ($u1 - $u0) * $j / double($m)}]
            g cvalue adj_c $u adj_x adj_y adj_z
            set p3 [list [g dval adj_x] [g dval adj_y] [g dval adj_z]]
            set p $p3
            if {$has2d && ![catch {g 2dcvalue adj_p $u adj_pu adj_pv}]} {
                g svalue adj_s [g dval adj_pu] [g dval adj_pv] adj_sx adj_sy adj_sz
                set p [list [g dval adj_sx] [g dval adj_sy] [g dval adj_sz]]
            }
            lassign $p3 a0 a1 a2; lassign $p b0 b1 b2
            set apart [expr {max($apart, sqrt(($a0-$b0)**2 + ($a1-$b1)**2 + ($a2-$b2)**2))}]
            g vertex adj_v {*}$p3
            set offa [expr {max($offa, [dist_to $sa])}]
            set offb [expr {max($offb, [dist_to $sb])}]
            g vertex adj_v {*}$p
            set d [dist_to [list $other]]
            if {$d > $wide} { set wide $d; set at $p }
            if {$prev ne {}} {
                lassign $prev x0 y0 z0; lassign $p x1 y1 z1
                set ds [expr {sqrt(($x1-$x0)**2 + ($y1-$y0)**2 + ($z1-$z0)**2)}]
                set len [expr {$len + $ds}]
                set area [expr {$area + 0.5 * ($d + $dprev) * $ds}]
            }
            set prev $p; set dprev $d
        }
        set total [expr {$total + $area}]
        if {$wide <= $dmin} { incr quiet; continue }
        set tol "?"; regexp {EDGE\s*:\s*MAX=(\S+)} [g tolerance $e] -> tol
        puts $::out [format "%s edge %d: length %.3f mm, tolerance %s mm; strip up to %.3e mm wide at (%.4f %.4f %.4f), strip area %.4f mm2; its 3D curve up to %.3e mm from its curve on the surface, %.3e mm from operand A, %.3e mm from operand B" $tag $i $len $tol $wide {*}$at $area $apart $offa $offb]
    }
    puts $::out [format "%s: %d edge(s) with no strip, %d without a curve on the surface; area outside the other result's face %.4f mm2" $tag $quiet $no2d $total]
    return $total
}
proc area {f} { set a "?"; regexp {Mass\s*:\s*(\S+)} [g sprops $f 1e-10 -full] -> a; return $a }
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
set cmd [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)]
g $cmd so sa sb
set m $::env(ADJ_M)
set dmin [expr {[info exists ::env(ADJ_MIN)] ? $::env(ADJ_MIN) : 1e-6}]
set fk [lindex [g explode sk f] [expr {$::env(ADJ_KFACE) - 1}]]
set fo [lindex [g explode so f] [expr {$::env(ADJ_OFACE) - 1}]]
set ak [area $fk]; set ao [area $fo]
puts $::out "K face $::env(ADJ_KFACE): area $ak mm2; O face $::env(ADJ_OFACE): area $ao mm2; O - K = [expr {$ao - $ak}] mm2"
set ok [strips $fo $fk "O" $m $dmin]
set ko [strips $fk $fo "K" $m $dmin]
puts $::out [format "strips: O outside K %.4f mm2, K outside O %.4f mm2, difference %.4f mm2 (areas differ by %.4f mm2)" $ok $ko [expr {$ok - $ko}] [expr {$ao - $ak}]]
