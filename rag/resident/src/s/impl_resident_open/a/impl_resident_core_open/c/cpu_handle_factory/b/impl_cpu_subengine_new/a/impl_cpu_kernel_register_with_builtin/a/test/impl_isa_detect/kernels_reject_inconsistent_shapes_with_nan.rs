use crate::b::builtin_kernel::BuiltinKernel;
use crate::a::cpu_score_kernel::CpuScoreKernel;
use crate::a::isa::Isa;
use crate::a::metric::Metric;
use std::iter::Iterator;
use std::ops::Index;
use crate::a::metric::Metric::Dot;

#[test]
fn kernels_reject_inconsistent_shapes_with_nan() {
    let k = BuiltinKernel {
        metric: Dot,
        isa: Isa::detect(),
    };
    let mut out = vec![0.0; 2];
    k.score(&[1.0, 2.0], &[1.0, 2.0, 3.0], 2, &mut out);
    assert_eq!(out[0], 5.0);
    assert!(out[1].is_nan());
    k.score(&[1.0], &[1.0, 2.0], 2, &mut out);
    assert!(out.iter().all(| v | v.is_nan()));
    let mut empty = vec![9.0; 3];
    k.score(&[], &[], 0, &mut empty);
    assert_eq!(empty, vec![0.0; 3]);
}
