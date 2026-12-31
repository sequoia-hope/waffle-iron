# Do each result's edges lie on the operands?
#
#   ADJ_M=16 ADJ_FAR=1e-3 run.sh edges_on_operands.tcl <op> <a> <b> <ours>
#
# Every edge of a boolean of A and B lies on the boundary of A or on the
# boundary of B (an intersection edge on both), whichever boolean it is.
# ADJ_M + 1 points on every edge of each result, each measured against the
# boundary (the shells) of both operands as read: the smaller of the two
# distances is how far that point is from where an edge can be. Reported
# per result: the largest such distance and where, and how many points lie
# beyond ADJ_FAR mm. It asks nothing of the other result, so it says which
# of two results that differ along their edges has its edges on the
# operands. It cannot see a face on the wrong side of an edge.
proc edge_points {name m} {
    set pts {}
    foreach e [g explode $name e] {
        if {[catch {g mkcurve adj_c $e}]} { continue }
        set txt [g dump adj_c]
        if {![regexp {Parameters\s*:\s*(\S+)\s+(\S+)} $txt -> u0 u1]} { continue }
        for {set j 0} {$j <= $m} {incr j} {
            set u [expr {$u0 + ($u1 - $u0) * $j / double($m)}]
            g cvalue adj_c $u adj_x adj_y adj_z
            lappend pts [list [g dval adj_x] [g dval adj_y] [g dval adj_z]]
        }
    }
    return $pts
}
proc dist_to {shells} {
    set best ""
    foreach sh $shells {
        if {[catch {g distmini adj_dd adj_v $sh}]} { continue }
        set d [g dval adj_dd_val]
        if {$best eq "" || $d < $best} { set best $d }
    }
    return $best
}
proc off_operands {pts far} {
    set sa [g explode sa sh]
    set sb [g explode sb sh]
    set max 0; set at {}; set n 0; set unmeasured 0
    foreach p $pts {
        lassign $p x y z
        g vertex adj_v $x $y $z
        set da [dist_to $sa]
        set db [dist_to $sb]
        if {$da eq "" && $db eq ""} { incr unmeasured; continue }
        if {$da eq ""} { set d $db } elseif {$db eq ""} { set d $da } else { set d [expr {min($da, $db)}] }
        if {$d > $far} { incr n }
        if {$d > $max} { set max $d; set at $p }
    }
    return [list $max $at $n $unmeasured]
}
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
set cmd [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)]
g $cmd so sa sb
set m $::env(ADJ_M)
set far [expr {[info exists ::env(ADJ_FAR)] ? $::env(ADJ_FAR) : 1e-3}]
foreach {nm lab} {sk "kernel result as read" so "OCCT result"} {
    set pts [edge_points $nm $m]
    lassign [off_operands $pts $far] max at n un
    puts $::out "$lab: [llength $pts] edge points; farthest from both operands' boundaries $max mm at $at; $n beyond $far mm; $un not measured; [lindex [split [g tolerance $nm] \n] 0]"
}
foreach {nm lab} {sa "operand A as read" sb "operand B as read"} {
    puts $::out "$lab: [lindex [split [g tolerance $nm] \n] 0]"
}
