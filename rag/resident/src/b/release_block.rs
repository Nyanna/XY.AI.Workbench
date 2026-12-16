use cudarc::driver::result::free_async;
use cudarc::driver::result::free_host;
use cudarc::driver::sys::CUstream;
use crate::a::block::Block;
use crate::a::text_gpu::textGpu;
use cudarc::driver::result;
use libc::c_void;
use std::result::Result;
use std::string::String;

pub(crate) fn release_block(stream: CUstream, block: &Block) -> Result<(), String> {
    if block.host.is_null() {
        unsafe { free_async(block.dev, stream) }.map_err(textGpu)
    } else {
        unsafe { free_host(block.host.cast::<c_void>()) }.map_err(textGpu)
    }
}
