use crate::f::gpu_error::GpuError;
#[cfg(test)]
use crate::f::gpu_error::tests::assert_error::assert_error;

#[test]
fn is_a_thread_safe_error() {
    assert_error::<GpuError>();
}
