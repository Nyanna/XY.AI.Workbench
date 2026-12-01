use crate::a::float_batch::FloatBatch;
#[cfg(test)]
use crate::g::create_default::a::impl_gpu_batch_compute_new::impl_gpu_batch_compute_new::tests::fb_::fb;

#[test]
fn batch_accessors() {
    let b = fb(2, 2, &[1.0, 2.0, 3.0, 4.0]);
    assert_eq!((b.rows(), b.cols()), (2, 2));
    assert_eq!(b.as_slice(), & [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(b.into_vec(), vec![1.0, 2.0, 3.0, 4.0]);
}
