use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::b::write_kernel_args::WriteKernelArgs;
use std::convert::From;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

/// Parameter block of `embedding_write`: `src`, `dst`, `n` as u64, `normalize`, `out_dtype` as
/// u32, native byte order, laid out like the kernel's `EmbeddingWriteParams`.
pub(crate) fn write_kernel_params(src: u64, args: &WriteKernelArgs) -> Result<Vec<u8>, String> {
    let out_dtype: u32 = match args.out_dtype {
        DTypeD::F32 => 0,
        DTypeD::F16 => 1,
        DTypeD::BF16 => 2,
        other => return Err(format!("the write kernel cannot emit {other:?}")),
    };
    let mut block = Vec::with_capacity(32);
    block.extend_from_slice(&src.to_ne_bytes());
    block.extend_from_slice(&args.dst.0.to_ne_bytes());
    block.extend_from_slice(&args.num_vectors.to_ne_bytes());
    block.extend_from_slice(&u32::from(args.normalize).to_ne_bytes());
    block.extend_from_slice(&out_dtype.to_ne_bytes());
    Ok(block)
}

#[cfg(test)]
#[path = "test/write_kernel_params.rs"]
mod tests;
