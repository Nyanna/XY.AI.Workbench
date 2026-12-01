use crate::a::sq_dist_cpu::sq_distCpu;

#[test]
fn sq_dist_basic_and_empty() {
    assert_eq!(sq_distCpu(& [], & []), 0.0);
    assert_eq!(sq_distCpu(& [1.0, 2.0], & [4.0, 6.0]), 25.0);
}
