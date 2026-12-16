use crate::g::impl_cpu_measurer_new::a::impl_workload_build::b::draw_unique_set::a::l2_normalize::l2_normalize;

#[test]
fn l2_normalize_cases() {
    let mut v = [3.0, 4.0];
    l2_normalize(&mut v);
    assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
    let mut z = [0.0, 0.0];
    l2_normalize(&mut z);
    assert_eq!(z, [0.0, 0.0]);
    let mut e: [f32; 0] = [];
    l2_normalize(&mut e);
}
