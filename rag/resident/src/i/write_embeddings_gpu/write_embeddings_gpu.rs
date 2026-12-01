use crate::a::access_error::AccessError;
use crate::a::adapter_error::AdapterError;
use crate::a::addr::Addr;
use crate::a::d_type::DType;
use crate::d::event::Event;
use crate::c::gpu_kernel::GpuKernel;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::d::kernel::Kernel;
use crate::a::kernel_error::KernelError;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::c::reservation::Reservation;
use crate::a::variant::Variant;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::i::write_embeddings_gpu::a::write_kernel_launcher::WriteKernelLauncher;
use crate::b::is_supported_output::is_supported_output;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

/// GPU path: enqueues the write kernel for `result` into `slot` and returns the ticket carrying
/// the event; no bytes are written on the host and nothing blocks on the GPU.
pub(crate) fn write_embeddings_gpu(
    register: &KernelRegister,
    launcher: &dyn WriteKernelLauncher,
    lane: &Lane,
    result: &LibTensor,
    norm: &PoolNorm,
    out_dtype: DType,
    slot: &Reservation,
) -> Result<GpuWriteTicket, OutputError> {
    if !is_supported_output(out_dtype) {
        return Err(OutputError::Incompatible(out_dtype));
    }
    if norm.dim == 0 {
        return Err(OutputError::PoolNorm(PoolNormError::ZeroDimension));
    }
    match result.dtype() {
        Ok(DType::F32) => {}
        Ok(other) => {
            return Err(
                OutputError::InvalidResult(format!("result dtype {other:?} is not F32")),
            );
        }
        Err(e) => return Err(OutputError::InvalidResult(e.to_string())),
    }
    let dims = result.dims();
    if dims.len() != 2 || dims[1] != norm.dim {
        return Err(
            OutputError::InvalidResult(
                format!("result dims {dims:?} do not match [n, {}]", norm.dim),
            ),
        );
    }
    let n = dims[0];
    let available = slot.target.end.saturating_sub(slot.target.start);
    let required = (n as u64)
        .checked_mul(norm.dim as u64)
        .and_then(|e| e.checked_mul(out_dtype.size_in_bytes() as u64));
    match required {
        Some(required) if required <= available => {}
        Some(required) => {
            return Err(OutputError::SlotTooSmall {
                required,
                available,
            });
        }
        None => {
            return Err(OutputError::SlotTooSmall {
                required: u64::MAX,
                available,
            });
        }
    }
    let dim = u32::try_from(norm.dim)
        .map_err(|_| OutputError::InvalidResult(
            format!("dim {} exceeds u32", norm.dim),
        ))?;
    let kernel = register
        .request(
            WRITE_KERNEL_NAME,
            DType::F32,
            Variant {
                dim: Some(dim),
                tile: None,
            },
        )
        .map_err(OutputError::Kernel)?;
    let kernel = match kernel {
        Kernel::Gpu(k) => k,
        Kernel::Library(_) | Kernel::Cpu(_) => {
            return Err(
                OutputError::Kernel(
                    KernelError::UnknownKernel(WRITE_KERNEL_NAME.to_string()),
                ),
            );
        }
    };
    if n > 0 {
        let args = WriteKernelArgs {
            num_vectors: n as u64,
            dim,
            normalize: norm.normalization == Normalization::L2,
            out_dtype,
            dst: slot.addr,
        };
        launcher
            .launch(lane, &kernel, &args, result)
            .map_err(|text| OutputError::Memory(AccessError::Backend(text)))?;
    }
    let event = lane.record_event().map_err(OutputError::Lane)?;
    Ok(GpuWriteTicket {
        result: result.clone(),
        event,
    })
}
