use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::CUdevice_attribute_enum as CUdevice_attribute;
use cudarc::driver::sys;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::device::get;
use cudarc::driver::result::device::get_name;
use cudarc::driver::result::device::total_mem;
use cudarc::driver::sys::CUdevice;

impl CudaBackend {
    pub(crate) fn describe(ordinal: u32) -> Result<(GpuDeviceInfo, CUdevice), String> {
        let dev = get(ordinal as i32).map_err(textCuda)?;
        let capability = ComputeCapability {
            major: Self::attribute(
                dev,
                sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR,
            )?,
            minor: Self::attribute(
                dev,
                sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR,
            )?,
        };
        let info = GpuDeviceInfo {
            ordinal,
            name: get_name(dev).map_err(textCuda)?,
            compute_capability: capability,
            multiprocessors: Self::attribute(
                dev,
                sys::CUdevice_attribute::CU_DEVICE_ATTRIBUTE_MULTIPROCESSOR_COUNT,
            )?,
            total_memory: unsafe { total_mem(dev) }.map_err(textCuda)? as u64,
        };
        Ok((info, dev))
    }
}
