use crate::a::device_block::DeviceBlock;
use crate::a::lib_tensor::LibTensor;
use crate::e::device_result::DeviceResult;
use crate::k::impl_gpu_backend_gpu_wrap_tensor::a::wrap_region::wrap_region::wrap_region;
use crate::t::gpu_workspace::GpuWorkspace;
use candle_core::Device;
use std::clone::Clone;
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
                let device = std::panic::catch_unwind(move || Device::new_cuda(ordinal));
                match device {
                    Ok(Ok(Device::Cuda(device))) => {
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
