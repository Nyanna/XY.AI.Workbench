use crate::c::access_region::AccessRegion;
use crate::a::adapter_error::AdapterError;
use crate::a::device_block::DeviceBlock;
use crate::e::device_result::DeviceResult;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::layout_layout::LayoutLayout;
use crate::a::lib_tensor::LibTensor;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::e::wrap_region::wrap_region::wrap_region;
use candle_core::Device::Cuda;
use candle_core::Device;
use std::clone::Clone;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;

impl GpuWorkspace {
    /// Candle view of a device output of rows of `dim` F32 values; valid while the region is.
    pub(crate) fn wrap(
        &self,
        result: &DeviceResult,
        dim: usize,
    ) -> Result<LibTensor, String> {
        self.rows_of(result, dim)?;
        let block = self
            .block
            .get_or_init(|| {
                let ordinal = self.ordinal as usize;
                let device = catch_unwind(move || Device::new_cuda(ordinal));
                match device {
                    Ok(Ok(Cuda(device))) => {
                        Ok(DeviceBlock {
                            device,
                            base_addr: self.base,
                            len_bytes: self.region.len() as u64,
                        })
                    }
                    Ok(Ok(_)) => Err("Candle opened no CUDA device".to_string()),
                    Ok(Err(e)) => Err(format!("CUDA device {}: {e}", self.ordinal)),
                    Err(_) => {
                        Err(
                            format!(
                                "CUDA device {}: driver initialization failed", self.ordinal
                            ),
                        )
                    }
                }
            })
            .clone()?;
        unsafe { wrap_region(&block, &result.handle, result.tensor.layout()) }
            .map_err(|e| format!("workspace view: {e:?}"))
    }
}
