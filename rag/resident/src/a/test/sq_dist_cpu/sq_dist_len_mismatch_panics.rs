use crate::a::sq_dist_cpu::sq_distCpu;

#[test]
#[should_panic(expected = "length mismatch")]
fn sq_dist_len_mismatch_panics() {
    sq_distCpu(&[1.0], &[1.0, 2.0]);
}
