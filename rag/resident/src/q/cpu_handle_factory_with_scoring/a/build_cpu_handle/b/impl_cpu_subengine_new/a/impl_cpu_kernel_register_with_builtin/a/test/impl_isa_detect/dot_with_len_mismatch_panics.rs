use crate::a::isa::Isa;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::dot_with::dot_with;

#[test]
#[should_panic(expected = "length mismatch")]
fn dot_with_len_mismatch_panics() {
    dot_with(Isa::detect(), &[1.0], &[1.0, 2.0]);
}
