# Random points of the operands' box: which result do the operands side with?
#
#   ADJ_N=300 ADJ_SEED=20261230 run.sh ray_sample.tcl <op> <a> <b> <ours>
#
# ADJ_N points, uniform in the bounding box of the two operands, each
# classed against operand A, operand B, the kernel's result as read and
# OCCT's result by ray parity (rays.tcl; no point classifier involved). A
# result is a set of closed shells, and parity is taken over all of them
# together: a point that lies inside two overlapping solids of one result
# counts as outside it, which is how a union returned as two
# interpenetrating bodies shows here. Prints how the points fall in the
# operands, the tally of which result agrees with what the operands make
# of each point, and the first points of every disagreement.
source [file join [file dirname [info script]] rays.tcl]
set op [load_step]
lassign $::box(sa_m) ax0 ay0 az0 ax1 ay1 az1
lassign $::box(sb_m) bx0 by0 bz0 bx1 by1 bz1
set x0 [expr {min($ax0,$bx0)}]; set y0 [expr {min($ay0,$by0)}]; set z0 [expr {min($az0,$bz0)}]
set x1 [expr {max($ax1,$bx1)}]; set y1 [expr {max($ay1,$by1)}]; set z1 [expr {max($az1,$bz1)}]
expr {srand($::env(ADJ_SEED))}
foreach k {kernel occt both neither} { set tally($k) 0; set shown($k) 0 }
foreach k {II Io oI oo} { set cls($k) 0 }
set split 0
for {set i 0} {$i < $::env(ADJ_N)} {incr i} {
    set x [expr {$x0 + rand()*($x1-$x0)}]; set y [expr {$y0 + rand()*($y1-$y0)}]; set z [expr {$z0 + rand()*($z1-$z0)}]
    lassign [classify $op $x $y $z] ra rb rk ro want k o
    # Rays that do not all give the same answer: counted, and judged by majority.
    foreach r [list $ra $rb $rk $ro] { if {$r ne "III" && $r ne "ooo"} { incr split; break } }
    set ina [expr {[regexp -all I $ra] >= 2 ? "I" : "o"}]; set inb [expr {[regexp -all I $rb] >= 2 ? "I" : "o"}]
    incr cls($ina$inb)
    set w [who $k $o]
    incr tally($w)
    if {$w ne "both" && $shown($w) < 4} {
        incr shown($w)
        puts $::out [format "  (%.8g %.8g %.8g): A %s B %s kernel %s OCCT %s -> A %s B is %s; agreeing: %s" $x $y $z $ra $rb $rk $ro $op [expr {$want ? "inside" : "outside"}] $w]
    }
}
puts $::out "points $::env(ADJ_N): in A and B $cls(II), in A only $cls(Io), in B only $cls(oI), in neither $cls(oo); points whose three rays did not all agree $split"
puts $::out "the operands side with the kernel alone $tally(kernel), OCCT alone $tally(occt), both $tally(both), neither $tally(neither)"
