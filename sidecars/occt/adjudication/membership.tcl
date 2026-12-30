# Is each result the boolean of its operands, point by point?
#
#   ADJ_POINTS=3000 ADJ_SEED=20261230 run.sh membership.tcl <op> <a> <b> <ours>
#
# ADJ_POINTS random points (Tcl's generator seeded with ADJ_SEED) over the
# operands' joint bounding box, each classified by OCCT's point classifier
# against operand A, operand B, the kernel's result as read and OCCT's own
# result. A point whose class in a result is not the class the operands
# give it is counted against that result, after a second look that tells a
# wrong shape from a wrong classification (`robust_in`). Also printed:
# OCCT's union, cut and intersection of fresh copies of the operands (do
# its three answers add up), and each result's Monte-Carlo volume.
#
# What it leans on: OCCT's classifier on the operands as read, which is
# wrong on some of them (P0050 step 1: operand A is reported to contain a
# column of points that runs out of its bounding box, and the second look
# does not catch it). Its point counts are evidence where the ray scripts
# (rays.tcl) agree; its three boolean volumes lean on no classifier.
proc solids_of {name} {
    set solids [g explode $name so]
    if {[llength $solids] == 0} { set solids [list $name] }
    return $solids
}
# number of solids of `name` the point is IN; -1 = on/failed somewhere
proc count_in {name x y z} {
    g point adj_pt $x $y $z
    set n 0
    foreach s $::solids($name) {
        if {[catch {g bclassify $s adj_pt} t]} { return -1 }
        if {[string match "*IN shape*" $t]} { incr n } elseif {![string match "*OUT of shape*" $t]} { return -1 }
    }
    return $n
}
proc boundary_dist {name x y z} {
    g vertex adj_v $x $y $z
    set dmin ""
    # A copy: `explode` names sub-shapes <name>_<i>, shells and solids alike.
    g tcopy $name adj_bd
    foreach sh [g explode adj_bd sh] {
        if {[catch {g distmini adj_dd adj_v $sh}]} { continue }
        set d [g dval adj_dd_val]
        if {$dmin eq "" || $d < $dmin} { set dmin $d }
    }
    return $dmin
}
# The class of a point by majority over the point and 8 others inside a ball
# that holds no boundary of the shape (radius a quarter of the point's
# distance to the boundary): the true class is constant in that ball, so a
# split vote is the classifier's, not the shape's.
proc robust_in {name x y z} {
    set d [boundary_dist $name $x $y $z]
    if {$d eq "" || $d <= 0} { return [list -1 0 0 $d] }
    set r [expr {0.25 * $d}]
    set in 0; set out 0
    foreach {dx dy dz} {0 0 0  1 0 0  -1 0 0  0 1 0  0 -1 0  0 0 1  0 0 -1  0.6 0.6 0.5  -0.5 -0.6 -0.6} {
        set c [count_in $name [expr {$x+$r*$dx}] [expr {$y+$r*$dy}] [expr {$z+$r*$dz}]]
        if {$c > 0} { incr in } elseif {$c == 0} { incr out }
    }
    return [list [expr {$in > $out}] $in $out $d]
}
proc vol {name} {
    if {[catch {g vprops $name 1e-9 -full} txt]} { return "none" }
    set m none
    regexp {Mass\s*:\s*(\S+)} $txt -> m
    return $m
}
set op $::env(OCCT_BOOLEAN_OP)
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
g tcopy sa sa_m
g tcopy sb sb_m
set cmd [dict get {union bfuse cut bcut intersect bcommon} $op]
g $cmd so sa sb
foreach nm {sa_m sb_m sk so} { set ::solids($nm) [solids_of $nm] }
puts $::out "volumes mm3: A [vol sa_m] B [vol sb_m] kernel-as-read [vol sk] ([llength $::solids(sk)] solids) OCCT [vol so] ([llength $::solids(so)] solids)"
# OCCT's other booleans on fresh copies of the operands as read: inclusion-exclusion
foreach {o2 c2} {union bfuse cut bcut intersect bcommon} {
    g tcopy sa_m ta; g tcopy sb_m tb
    if {[catch {g $c2 tr ta tb} m]} { puts $::out "OCCT $o2: raised"; continue }
    set chk [g checkshape tr]
    puts $::out "OCCT $o2 of fresh copies: volume [vol tr] solids [llength [g explode tr so]] valid [string match *valid* $chk]"
}
set n $::env(ADJ_POINTS)
expr {srand($::env(ADJ_SEED))}
set ba [lrange [g bounding sa_m] 0 5]
set bb [lrange [g bounding sb_m] 0 5]
for {set c 0} {$c < 3} {incr c} {
    set lo($c) [expr {min([lindex $ba $c],[lindex $bb $c])}]
    set hi($c) [expr {max([lindex $ba [expr {$c+3}]],[lindex $bb [expr {$c+3}]])}]
}
set cnt [dict create]
set used 0; set skipped 0
foreach w {k o} { set bad($w) 0; set art($w) 0; set multi($w) 0; set list($w) {}; set inside($w) 0 }
for {set i 0} {$i < $n} {incr i} {
    set x [expr {$lo(0) + ($hi(0)-$lo(0))*rand()}]
    set y [expr {$lo(1) + ($hi(1)-$lo(1))*rand()}]
    set z [expr {$lo(2) + ($hi(2)-$lo(2))*rand()}]
    set ca [count_in sa_m $x $y $z]
    set cb [count_in sb_m $x $y $z]
    set cc(k) [count_in sk $x $y $z]
    set cc(o) [count_in so $x $y $z]
    if {$ca < 0 || $cb < 0 || $cc(k) < 0 || $cc(o) < 0} { incr skipped; continue }
    incr used
    set ia [expr {$ca > 0}]; set ib [expr {$cb > 0}]
    switch $op {
        union { set want [expr {$ia || $ib}] }
        cut { set want [expr {$ia && !$ib}] }
        intersect { set want [expr {$ia && $ib}] }
    }
    dict incr cnt "A$ia,B$ib"
    foreach {w nm} {k sk o so} {
        if {$cc($w) > 0} { incr inside($w) }
        if {$cc($w) > 1} { incr multi($w) }
        if {($cc($w) > 0) != $want} {
            # Is it the classifier? Vote inside boundary-free balls, for every shape.
            lassign [robust_in sa_m $x $y $z] ra
            lassign [robust_in sb_m $x $y $z] rb
            lassign [robust_in $nm $x $y $z] rr rin rout rd
            switch $op {
                union { set rwant [expr {$ra == 1 || $rb == 1}] }
                cut { set rwant [expr {$ra == 1 && $rb != 1}] }
                intersect { set rwant [expr {$ra == 1 && $rb == 1}] }
            }
            if {$ra < 0 || $rb < 0 || $rr < 0} {
                incr art($w)
            } elseif {$rr != $rwant} {
                incr bad($w)
                if {[llength $list($w)] < 10} { lappend list($w) [format "(%.6g %.6g %.6g A=%d B=%d result=%d boundary %.4g mm away)" $x $y $z $ra $rb $rr $rd] }
            } else {
                incr art($w)
            }
        }
    }
}
set vbox [expr {($hi(0)-$lo(0))*($hi(1)-$lo(1))*($hi(2)-$lo(2))}]
puts $::out "points $n used $used on-or-failed $skipped box_volume_mm3 $vbox classes $cnt"
foreach {w label} {k "kernel result" o "OCCT result  "} {
    set v [expr {$vbox * $inside($w) / double($used)}]
    set se [expr {$vbox * sqrt($inside($w) * double($used - $inside($w)) / $used) / $used}]
    puts $::out "$label: $bad($w) points not in (A $op B) as it should be; $art($w) classifier artifacts (vote reversed in a boundary-free ball); $multi($w) points inside more than one of its solids; Monte-Carlo volume [format %.6g $v] +- [format %.2g $se]; $list($w)"
}
