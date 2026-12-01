#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::env_kernel::EnvKernel;
#[cfg(test)]
use crate::i::register_score_kernels::register_score_kernels::tests::env_with_kernel::env_withKernel;

pub(crate) fn envKernel() -> EnvKernel {
    env_withKernel(true)
}
