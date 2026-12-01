use crate::a::dot_cpu::dotCpu;

#[test]
#[should_panic]
fn dot_len_mismatch_panics() {
    dotCpu(&[1.0], &[1.0, 2.0]);
}
