use crate::a::adapter_error::AdapterError;
use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::d::event::Event;
use crate::c::gpu_kernel::GpuKernel;
use crate::e::gpu_write_ticket::GpuWriteTicket;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::c::lib_kernel_entry::LibKernelEntry;
use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::c::reservation::Reservation;
use crate::a::variant::Variant;
use crate::a::write_kernel_name::WRITE_KERNEL_NAME;
use crate::b::write_kernel_args::WriteKernelArgs;
use crate::f::write_kernel_launcher::WriteKernelLauncher;
use crate::b::is_supported_output::is_supported_output;
use crate::a::access_error::AccessError::Backend;
use crate::d::kernel_enum::Kernel::Cpu;
use crate::d::kernel_enum::Kernel::Gpu;
use crate::d::kernel_enum::Kernel::Library;
use crate::a::kernel_error::KernelError::UnknownKernel;
use crate::d::output_error::OutputError::Incompatible;
use crate::d::output_error::OutputError::InvalidResult;
use crate::d::output_error::OutputError::Kernel as OutputErrorKernel;
use crate::d::output_error::OutputError::Lane as OutputErrorLane;
use crate::d::output_error::OutputError::Memory;
use crate::d::output_error::OutputError::PoolNorm as OutputErrorPoolNorm;
use crate::d::output_error::OutputError::SlotTooSmall;
use crate::a::pool_norm_error::PoolNormError::ZeroDimension;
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
    out_dtype: DTypeD,
    slot: &Reservation,
) -> Result<GpuWriteTicket, OutputError> {
    if !is_supported_output(out_dtype) {
        return Err(Incompatible(out_dtype));
    }
    if norm.dim == 0 {
        return Err(OutputErrorPoolNorm(ZeroDimension));
    }
    match result.dtype() {
        Ok(DTypeD::F32) => {}
        Ok(other) => {
            return Err(
                InvalidResult(format!("result dtype {other:?} is not F32")),
            );
        }
        Err(e) => return Err(InvalidResult(e.to_string())),
    }
    let dims = result.dims();
    if dims.len() != 2 || dims[1] != norm.dim {
        return Err(
            InvalidResult(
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
            return Err(SlotTooSmall {
                required,
                available,
            });
        }
        None => {
            return Err(SlotTooSmall {
                required: u64::MAX,
                available,
            });
        }
    }
    let dim = u32::try_from(norm.dim)
        .map_err(|_| InvalidResult(
            format!("dim {} exceeds u32", norm.dim),
        ))?;
    let kernel = register
        .request(
            WRITE_KERNEL_NAME,
            DTypeD::F32,
            Variant {
                dim: Some(dim),
                tile: None,
            },
        )
        .map_err(OutputErrorKernel)?;
    let kernel = match kernel {
        Gpu(k) => k,
        Library(_) | Cpu(_) => {
            return Err(
                OutputErrorKernel(
                    UnknownKernel(WRITE_KERNEL_NAME.to_string()),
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
            .map_err(|text| Memory(Backend(text)))?;
    }
    let event = lane.record_event().map_err(OutputErrorLane)?;
    Ok(GpuWriteTicket {
        result: result.clone(),
        event,
    })
}
