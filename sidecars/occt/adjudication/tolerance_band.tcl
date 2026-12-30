# How much area does OCCT's own tolerance leave undetermined, per surface type?
#
#   run.sh tolerance_band.tcl <op> <a> <b> <ours>
#
# OCCT states, on every edge and vertex of a shape, a tolerance: the
# distance within which that boundary is where it says. A face's area is
# therefore known to OCCT only to within (the face's perimeter) x (the
# largest tolerance on the face). This script sums that product over the
# faces of each surface type, for OCCT's result (O) and for the kernel's
# result as read (K), and prints it beside the two areas of that type and
# their difference. A difference smaller than OCCT's own bound for its
# result is not one OCCT can assert.
proc type_of {face} {
    g mksurface adj_s $face
    foreach line [split [g dump adj_s] "\n"] {
        set line [string trim $line]
        foreach {word type} {Plane plane CylindricalSurface cylinder ConicalSurface cone SphericalSurface sphere ToroidalSurface torus} {
            if {$line eq $word} { return $type }
        }
    }
    return other
}
proc bands {name tag} {
    foreach f [g explode $name f] {
        set type [type_of $f]
        set a 0
        regexp {Mass\s*:\s*(\S+)} [g sprops $f 1e-10 -full] -> a
        set per 0.0
        foreach e [g explode $f e] {
            set l 0
            regexp {Mass\s*:\s*(\S+)} [g lprops $e 1e-10 -full] -> l
            set per [expr {$per + $l}]
        }
        set tol 0
        regexp {Tolerance MAX=(\S+)} [g tolerance $f] -> tol
        if {![info exists area($type)]} { set area($type) 0.0; set band($type) 0.0; set n($type) 0; set worst($type) 0.0 }
        set area($type) [expr {$area($type) + $a}]
        set band($type) [expr {$band($type) + $per * $tol}]
        if {$tol > $worst($type)} { set worst($type) $tol }
        incr n($type)
    }
    set out {}
    foreach type [lsort [array names area]] {
        puts $::out [format "%s %-8s faces %3d area %.12e mm2; perimeter x tolerance summed %.3e mm2 (largest tolerance %.3e mm)" $tag $type $n($type) $area($type) $band($type) $worst($type)]
        lappend out $type [list $area($type) $band($type)]
    }
    return $out
}
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
g [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)] so sa sb
set k [bands sk K]
set o [bands so O]
foreach type [lsort -unique [concat [dict keys $k] [dict keys $o]]] {
    if {![dict exists $k $type] || ![dict exists $o $type]} { puts $::out "$type: in one result only"; continue }
    lassign [dict get $k $type] ak bk
    lassign [dict get $o $type] ao bo
    set d [expr {abs($ak - $ao)}]
    set rel [expr {$d / max(abs($ak), abs($ao))}]
    puts $::out [format "%-8s areas differ by %.3e mm2 (relative %.3e); OCCT's bound for its own result %.3e mm2: the difference is %s it" $type $d $rel $bo [expr {$d <= $bo ? "within" : "OUTSIDE"}]]
}
