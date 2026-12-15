use crate::e::cuda_backend::CudaBackend;
use crate::a::text_cuda::textCuda;
use cudarc::driver::result as drv;
use cudarc::driver::result;
use cudarc::driver::sys::CUdevice_attribute_enum as CUdevice_attribute;
use cudarc::driver::sys;
use std::convert::TryFrom;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use cudarc::driver::result::device::get_attribute;
use cudarc::driver::sys::CUdevice;

impl CudaBackend {
    pub(crate) fn attribute(
        dev: CUdevice,
        attribute: sys::CUdevice_attribute,
    ) -> Result<u32, String> {
        let value = unsafe { get_attribute(dev, attribute) }
            .map_err(textCuda)?;
        Ok(u32::try_from(value).unwrap_or(0))
    }
}
