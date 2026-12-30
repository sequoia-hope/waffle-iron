# Where the two results differ, which one do the operands side with?
#
#   ADJ_TOP=6 ADJ_N=10 ADJ_SEED=20261230 [ADJ_FRACTION=0.25] run.sh difference_probe.tcl <op> <a> <b> <ours>
#
# A vertex of one result that lies far from the other result's boundary
# marks a place where one has boundary and the other has none. Around each
# of the ADJ_TOP farthest such vertices (those beyond ADJ_FRACTION of the
# largest distance) — in a ball of half that distance, which therefore
# holds none of the other result's boundary — ADJ_N random points are
# classed against operand A, operand B, the kernel's result as read and
# OCCT's result by ray parity (rays.tcl; no point classifier involved).
# Where the two results class a point differently, exactly one of them
# agrees with what the operands make of it: the tally says which, and how
# often.
#
# What it leans on: OCCT's reading of the four shapes and its
# point-to-face distance; no boolean beyond the one being judged. A row
# whose files carry sampled curves is best probed on its refined files
# (`*.refined.step`, written by the parity run): as exported, the kernel's
# result is trimmed along chords, and a point in the sliver between a
# chord and its curve is classed by the chord.
source [file join [file dirname [info script]] rays.tcl]
# {distance x y z} of every vertex of `from`, farthest from `to`'s shells first.
proc far_vertices {from to} {
    g tcopy $from adj_f
    set out {}
    foreach v [g explode adj_f v] {
        set best ""
        foreach sh $::shells($to) {
            if {[catch {g distmini adj_dd $v $sh}]} { continue }
            set d [g dval adj_dd_val]
            if {$best eq "" || $d < $best} { set best $d }
        }
        if {$best eq ""} { continue }
        g mkpoint adj_p $v
        g coord adj_p adj_x adj_y adj_z
        lappend out [list $best [g dval adj_x] [g dval adj_y] [g dval adj_z]]
    }
    return [lsort -real -decreasing -index 0 $out]
}
set op [load_step]
g tcopy sk adj_n_sk
g tcopy so adj_n_so
# A shape that is itself one solid explodes into no solids.
puts $::out "kernel result as read: [expr {max(1, [llength [g explode adj_n_sk so]])}] solid(s); OCCT result: [expr {max(1, [llength [g explode adj_n_so so]])}] solid(s)"
expr {srand($::env(ADJ_SEED))}
set top $::env(ADJ_TOP)
set n $::env(ADJ_N)
set fraction 0.25
if {[info exists ::env(ADJ_FRACTION)]} { set fraction $::env(ADJ_FRACTION) }
foreach {from to label} {sk so "kernel vertices far from OCCT's boundary" so sk "OCCT vertices far from the kernel's boundary"} {
    set ranked [far_vertices $from $to]
    set dmax [lindex $ranked 0 0]
    puts $::out "$label: [llength $ranked] vertices, farthest $dmax mm"
    foreach k {kernel occt both neither} { set tally($k) 0 }
    set used 0
    foreach v $ranked {
        lassign $v d x y z
        # Only places where the results differ: beyond a fraction of the
        # largest distance, and not a distance of rounding size.
        if {$used >= $top || $d < $fraction * $dmax || $d <= 1e-6 * $::span($to)} { break }
        incr used
        foreach k {kernel occt both neither} { set here($k) 0 }
        set r [expr {0.5 * $d}]
        set done 0
        while {$done < $n} {
            set dx [expr {2*rand()-1}]; set dy [expr {2*rand()-1}]; set dz [expr {2*rand()-1}]
            if {$dx*$dx + $dy*$dy + $dz*$dz > 1} { continue }
            incr done
            lassign [classify $op [expr {$x + $r*$dx}] [expr {$y + $r*$dy}] [expr {$z + $r*$dz}]] ra rb rk ro want k o
            incr here([who $k $o])
        }
        puts $::out [format "  vertex (%.6g %.6g %.6g), %.4g mm away: of %d points the operands side with the kernel alone %d, OCCT alone %d, both %d, neither %d" $x $y $z $d $n $here(kernel) $here(occt) $here(both) $here(neither)]
        foreach k {kernel occt both neither} { incr tally($k) $here($k) }
    }
    puts $::out "  total over $used vertices: kernel alone $tally(kernel), OCCT alone $tally(occt), both $tally(both), neither $tally(neither)"
}
