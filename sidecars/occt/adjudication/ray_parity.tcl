# Given points, which result do the operands side with?
#
#   ADJ_PTS="x y z;x y z;…" run.sh ray_parity.tcl <op> <a> <b> <ours>
#
# For each point: its class in operand A, operand B, the kernel's result
# as read and OCCT's result, each as three ray answers (rays.tcl: I
# inside, o outside; no point classifier involved), then what the operands
# make of the point and which result agrees.
source [file join [file dirname [info script]] rays.tcl]
set op [load_step]
foreach k {kernel occt both neither} { set tally($k) 0 }
foreach p [split $::env(ADJ_PTS) ";"] {
    lassign $p x y z
    lassign [classify $op $x $y $z] ra rb rk ro want k o
    incr tally([who $k $o])
    puts $::out "($x $y $z): A $ra B $rb kernel $rk OCCT $ro -> A $op B is [expr {$want ? {inside} : {outside}}]; agreeing: [who $k $o]"
}
puts $::out "total: the operands side with the kernel alone $tally(kernel), OCCT alone $tally(occt), both $tally(both), neither $tally(neither)"
