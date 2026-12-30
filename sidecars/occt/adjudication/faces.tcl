# Every face of the kernel's result as read (K) and of OCCT's result (O):
# its area (adaptive, 1e-10), its edge count and its surface as OCCT dumps
# it. Which faces carry an area difference.
#
#   run.sh faces.tcl <op> <a> <b> <ours>
proc face_list {name tag} {
    set i 0
    foreach f [g explode $name f] {
        incr i
        g mksurface adj_s $f
        set txt [g dump adj_s]
        set lines {}
        foreach line [split $txt "\n"] { set line [string trim $line]; if {$line ne "" && ![string match "\\**" $line]} { lappend lines $line } }
        set a "?"
        regexp {Mass\s*:\s*(\S+)} [g sprops $f 1e-10 -full] -> a
        set ne [llength [g explode $f e]]
        puts $::out "$tag $i area $a edges $ne | [join [lrange $lines 0 5] { ; }]"
    }
}
g testreadstep $::env(OCCT_BOOLEAN_A) sa
g testreadstep $::env(OCCT_BOOLEAN_B) sb
g testreadstep $::env(OCCT_BOOLEAN_OURS) sk
set cmd [dict get {union bfuse cut bcut intersect bcommon} $::env(OCCT_BOOLEAN_OP)]
g $cmd so sa sb
face_list sk K
face_list so O
