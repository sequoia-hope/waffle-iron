# Do the two results have the same edges?
#
#   ADJ_M=16 run.sh skeleton.tcl <op> <a> <b> <ours>
#
# ADJ_M + 1 points on every edge of each result, each measured against the
# other result's boundary (its shells): the largest distance, both ways.
# Then each result's volume and area by OCCT's two integrators (fixed order
# and adaptive to 1e-9) and its largest tolerance: two results with one
# skeleton and the same surfaces are one shape, and what then differs is a
# measure.
proc edge_points {name m} {
    set pts {}
    set len 0.0
    foreach e [g explode $name e] {
        if {[catch {g mkcurve adj_c $e}]} { continue }
        set txt [g dump adj_c]
        if {![regexp {Parameters\s*:\s*(\S+)\s+(\S+)} $txt -> u0 u1]} { continue }
        catch { regexp {Mass\s*:\s*(\S+)} [g lprops $e -full] -> l; set len [expr {$len + $l}] }
        for {set j 0} {$j <= $m} {incr j} {
            set u [expr {$u0 + ($u1 - $u0) * $j / double($m)}]
            g cvalue adj_c $u adj_x adj_y adj_z
            lappend pts [list [g dval adj_x] [g dval adj_y] [g dval adj_z]]
        }
    }
    return [list $pts $len]
}
proc max_dist {pts to} {
    set shells [g explode $to sh]
    set max 0; set at {}
    foreach p $pts {
        lassign $p x y z
        g vertex adj_v $x $y $z
        set best ""
        foreach sh $shells {
            if {[catch {g distmini adj_dd adj_v $sh}]} { continue }
            set d [g dval adj_dd_val]
            if {$best eq "" || $d < $best} { set best $d }
        }
        if {$best ne "" && $best > $max} { set max $best; set at $p }
    }
    return [list $max $at]
}
proc num {cmd name args} { set v "?"; regexp {Mass\s*:\s*(\S+)} [g $cmd $name {*}$args -full] -> v; return $v }
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
set cmd [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)]
g $cmd so sa sb
set m $::env(ADJ_M)
lassign [edge_points sk $m] pk lk
lassign [edge_points so $m] po lo
lassign [max_dist $pk so] dko ako
lassign [max_dist $po sk] dok aok
puts $::out "kernel result as read: [llength $pk] edge points, edge length $lk mm; farthest from OCCT's boundary $dko mm at $ako"
puts $::out "OCCT result: [llength $po] edge points, edge length $lo mm; farthest from the kernel's boundary $dok mm at $aok"
foreach {nm lab} {sk "kernel result as read" so "OCCT result"} {
    puts $::out "$lab: volume fixed-order [num vprops $nm] adaptive(1e-9) [num vprops $nm 1e-9]; area fixed-order [num sprops $nm] adaptive(1e-9) [num sprops $nm 1e-9]; [lindex [split [g tolerance $nm] \n] 0]"
}
