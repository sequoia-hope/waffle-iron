# Is a point inside a shape? Decided without OCCT's point classifier.
# Sourced by ray_parity.tcl and difference_probe.tcl.
#
# OCCT's classifier (`bclassify`) is wrong on some shapes as read: on
# P0050's operand A it reports IN along a whole column of points that runs
# out of the shape's bounding box. These procedures ask OCCT a different
# question — the distance from a point to a shape's faces (`distmini`
# against each shell) — and walk three rays from the point to outside the
# shape's bounding box by that distance (a step that long cannot cross a
# face). Each time the distance reaches zero the ray has met the boundary;
# an odd number of meetings puts the point inside. A ray that grazes a face
# or meets an edge can miscount, so three rays are walked: `class3` returns
# the three answers (I inside, o outside, ? no answer) and their majority.
proc dist {name x y z} {
    g vertex adj_v $x $y $z
    set best ""
    foreach sh $::shells($name) {
        if {[catch {g distmini adj_dd adj_v $sh}]} { continue }
        set d [g dval adj_dd_val]
        if {$best eq "" || $d < $best} { set best $d }
    }
    return $best
}
# Boundary meetings along the ray from (x y z) in direction (ux uy uz), to `far`.
proc meetings {name x y z ux uy uz far eps} {
    set t 0.0
    set n 0
    set steps 0
    while {$t < $far && $steps < 4000} {
        incr steps
        set d [dist $name [expr {$x+$t*$ux}] [expr {$y+$t*$uy}] [expr {$z+$t*$uz}]]
        if {$d eq ""} { return -1 }
        if {$d < $eps} {
            incr n
            # Step across, until clear of the face just met: by a length
            # that doubles, so that a ray running along a face leaves it.
            set jump [expr {20*$eps}]
            while {1} {
                set t [expr {$t + $jump}]
                set jump [expr {2*$jump}]
                set d [dist $name [expr {$x+$t*$ux}] [expr {$y+$t*$uy}] [expr {$z+$t*$uz}]]
                if {$d eq "" || $d >= $eps || $t >= $far} { break }
            }
        } else {
            set t [expr {$t + $d}]
        }
    }
    if {$steps >= 4000} { return -1 }
    return $n
}
proc class3 {name x y z} {
    set out ""
    set votes 0
    foreach {ux uy uz} {0.8017837 0.5345225 0.2672612  -0.3015113 0.9045340 -0.3015113  0.1825742 -0.3651484 0.9128709} {
        set n [meetings $name $x $y $z $ux $uy $uz $::far($name) $::eps($name)]
        if {$n < 0} { append out "?" } elseif {$n % 2} { append out "I"; incr votes } else { append out "o" }
    }
    return [list $out [expr {$votes >= 2}]]
}
# Read the step's three files, run OCCT's boolean, and prepare the four
# shapes (sa_m, sb_m: the operands; sk: the kernel's result as read; so:
# OCCT's result) for `classify`.
proc load_step {} {
    set op $::env(OCCT_BOOLEAN_OP)
    g testreadstep $::env(OCCT_BOOLEAN_A) sa
    g testreadstep $::env(OCCT_BOOLEAN_B) sb
    g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
    g tcopy sa sa_m
    g tcopy sb sb_m
    g [dict get {union bfuse cut bcut intersect bcommon} $op] so sa sb
    foreach nm {sa_m sb_m sk so} {
        g tcopy $nm adj_c_$nm
        set ::shells($nm) [g explode adj_c_$nm sh]
        lassign [g bounding $nm] x0 y0 z0 x1 y1 z1
        set span [expr {sqrt(($x1-$x0)**2 + ($y1-$y0)**2 + ($z1-$z0)**2)}]
        set ::span($nm) $span
        # A face is met within a billionth of the shape's size.
        set ::eps($nm) [expr {1e-9 * $span}]
        set ::box($nm) [list $x0 $y0 $z0 $x1 $y1 $z1]
    }
    return $op
}
# The point against all four shapes: {rays-A rays-B rays-kernel rays-OCCT
# want kernel-agrees occt-agrees}, `want` being what `op` makes of the
# operands' answers.
proc classify {op x y z} {
    foreach nm {sa_m sb_m sk so} {
        # Far enough to leave the box from wherever the point is.
        lassign $::box($nm) x0 y0 z0 x1 y1 z1
        set reach [expr {sqrt(max(($x-$x0)**2,($x-$x1)**2) + max(($y-$y0)**2,($y-$y1)**2) + max(($z-$z0)**2,($z-$z1)**2))}]
        set ::far($nm) [expr {$reach + 0.01*$::span($nm)}]
        lassign [class3 $nm $x $y $z] r($nm) in($nm)
    }
    switch $op {
        union { set want [expr {$in(sa_m) || $in(sb_m)}] }
        cut { set want [expr {$in(sa_m) && !$in(sb_m)}] }
        intersect { set want [expr {$in(sa_m) && $in(sb_m)}] }
    }
    return [list $r(sa_m) $r(sb_m) $r(sk) $r(so) $want [expr {$in(sk) == $want}] [expr {$in(so) == $want}]]
}
proc who {k o} { return [expr {$k && $o ? "both" : ($k ? "kernel" : ($o ? "occt" : "neither"))}] }
