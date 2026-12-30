# The area of each result's plane faces, without OCCT's surface integrator.
#
#   ADJ_M=20000 run.sh plane_area.tcl <op> <a> <b> <ours>
#
# A plane face's area is the circulation of its boundary:
# (1/2) |sum over its edges of the integral of (p x dp) . n|, each edge
# taken in the sense its wire uses it. Each edge is walked as a polygon
# through ADJ_M + 1 points of OCCT's own 3D curve of the edge (no
# derivative: an edge of OCCT's can be a polyline of tens of thousands of
# poles), and again through every second point: the two values printed
# side by side show how far the polygon has converged. Nothing of OCCT's
# area code is involved. Printed beside OCCT's `sprops` of the same face
# (adaptive to 1e-10, and fixed order), for the kernel's result as read
# (K) and OCCT's result (O), with the plane total.
proc plane_normal {face} {
    g mksurface adj_s $face
    set txt [g dump adj_s]
    set plane 0
    foreach line [split $txt "\n"] { if {[string trim $line] eq "Plane"} { set plane 1 } }
    if {!$plane} { return "" }
    if {![regexp {Axis\s*:\s*([-0-9.eE+]+),\s*([-0-9.eE+]+),\s*([-0-9.eE+]+)} $txt -> nx ny nz]} { return "" }
    return [list $nx $ny $nz]
}
# {area through m + 1 points per edge, area through m/2 + 1}; m is even.
proc circulation {face n m} {
    lassign $n nx ny nz
    set fine 0.0
    set coarse 0.0
    set origin ""
    foreach w [g explode $face w] {
        foreach e [g explode $w e] {
            if {[catch {g mkcurve adj_c $e}]} { return "" }
            if {![regexp {Parameters\s*:\s*(\S+)\s+(\S+)} [g dump adj_c] -> u0 u1]} { return "" }
            set sign [expr {[regexp {Shape : \d+, REVERSED} [g dump $e]] ? -1.0 : 1.0}]
            set h [expr {($u1 - $u0) / double($m)}]
            set sf 0.0
            set sc 0.0
            for {set j 0} {$j <= $m} {incr j} {
                g cvalue adj_c [expr {$u0 + $h * $j}] adj_x adj_y adj_z
                set x [g dval adj_x]; set y [g dval adj_y]; set z [g dval adj_z]
                # Measured from the face's first point: the circulation of a
                # closed boundary does not depend on the origin, its rounding does.
                if {$origin eq ""} { set origin [list $x $y $z] }
                lassign $origin ox oy oz
                set x [expr {$x - $ox}]; set y [expr {$y - $oy}]; set z [expr {$z - $oz}]
                if {$j > 0} {
                    set sf [expr {$sf + ($py*$z - $pz*$y)*$nx + ($pz*$x - $px*$z)*$ny + ($px*$y - $py*$x)*$nz}]
                }
                if {$j > 0 && $j % 2 == 0} {
                    set sc [expr {$sc + ($qy*$z - $qz*$y)*$nx + ($qz*$x - $qx*$z)*$ny + ($qx*$y - $qy*$x)*$nz}]
                }
                set px $x; set py $y; set pz $z
                if {$j % 2 == 0} { set qx $x; set qy $y; set qz $z }
            }
            set fine [expr {$fine + $sign * $sf}]
            set coarse [expr {$coarse + $sign * $sc}]
        }
    }
    return [list [expr {abs($fine) / 2.0}] [expr {abs($coarse) / 2.0}]]
}
proc planes {name tag m} {
    set i 0
    set sc 0.0; set sa 0.0; set sf 0.0
    foreach f [g explode $name f] {
        incr i
        set n [plane_normal $f]
        if {$n eq ""} { continue }
        set both [circulation $f $n $m]
        set a "?"; set fx "?"
        regexp {Mass\s*:\s*(\S+)} [g sprops $f 1e-10 -full] -> a
        regexp {Mass\s*:\s*(\S+)} [g sprops $f -full] -> fx
        if {$both eq ""} { puts $::out "$tag face $i: no boundary curve read"; continue }
        lassign $both c half
        puts $::out [format "%s face %d: boundary polygon %.12e (through half the points %.12e), OCCT adaptive %.12e (relative %.2e), OCCT fixed order %.12e (relative %.2e)" $tag $i $c $half $a [expr {abs($c-$a)/$c}] $fx [expr {abs($c-$fx)/$c}]]
        set sc [expr {$sc + $c}]; set sa [expr {$sa + $a}]; set sf [expr {$sf + $fx}]
    }
    puts $::out [format "%s plane total: boundary polygon %.12e, OCCT adaptive %.12e, OCCT fixed order %.12e" $tag $sc $sa $sf]
}
set m 20000
if {[info exists ::env(ADJ_M)]} { set m $::env(ADJ_M) }
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
g [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)] so sa sb
planes sk K $m
planes so O $m
