use crate::a::arch_level::ArchLevel;
use crate::a::d_type::DType;
use crate::i::register_score_kernels::a::entry_score_dot::ENTRY_SCORE_DOT;
use crate::i::register_score_kernels::a::entry_score_negl2::ENTRY_SCORE_NEGL2;
use crate::a::kernel_score_dot::KERNEL_SCORE_DOT;
use crate::a::kernel_score_negl2::KERNEL_SCORE_NEGL2;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::b::kernel_source::KernelSource;
use crate::i::register_score_kernels::a::score_dot_body::SCORE_DOT_BODY;
use crate::i::register_score_kernels::a::score_negl2_body::SCORE_NEGL2_BODY;
use std::option::Option::None;
use std::result::Result;

/// Registers the `score_dot` and `score_negl2` JIT sources.
pub(crate) fn register_score_kernels(register: &KernelRegister) -> Result<(), KernelError> {
    register
        .register_source(KernelSource {
            name: KERNEL_SCORE_DOT,
            body: SCORE_DOT_BODY,
            entry: ENTRY_SCORE_DOT,
            dtypes: SCORE_DTYPES,
            precompiled: None,
        })?;
    register
        .register_source(KernelSource {
            name: KERNEL_SCORE_NEGL2,
            body: SCORE_NEGL2_BODY,
            entry: ENTRY_SCORE_NEGL2,
            dtypes: SCORE_DTYPES,
            precompiled: None,
        })
}

pub(crate) const SCORE_DTYPES: &[DType] = &[DType::F32, DType::F16];

#[cfg(test)]
#[path = "test/register_score_kernels.rs"]
mod tests;
