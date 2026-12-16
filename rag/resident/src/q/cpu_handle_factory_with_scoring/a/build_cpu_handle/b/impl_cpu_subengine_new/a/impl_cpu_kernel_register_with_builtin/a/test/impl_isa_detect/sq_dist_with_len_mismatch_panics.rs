use crate::a::isa::Isa;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::sq_dist_with::sq_dist_with;

#[test]
#[should_panic(expected = "length mismatch")]
fn sq_dist_with_len_mismatch_panics() {
    sq_dist_with(Isa::detect(), &[1.0], &[1.0, 2.0]);
}
