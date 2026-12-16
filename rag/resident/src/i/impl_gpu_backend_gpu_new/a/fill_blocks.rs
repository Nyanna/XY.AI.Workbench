use crate::b::arena::Arena;
use crate::a::block::Block;
use crate::c::slot_of::slot_of;
use crate::a::text_gpu::textGpu;
use crate::a::arena_kind::ArenaKind::MappedHost;
use cudarc::driver::result::free_async;
use cudarc::driver::result::free_host;
use cudarc::driver::result::malloc_async;
use cudarc::driver::result::malloc_host;
use cudarc::driver::result::memset_d8_async;
use cudarc::driver::sys::CU_MEMHOSTALLOC_DEVICEMAP;
use cudarc::driver::sys::CUdeviceptr;
use cudarc::driver::sys::CUstream;
use cudarc::driver::sys::cuMemHostGetDevicePointer_v2;
use std::cmp::PartialEq;
use std::convert::TryFrom;
use std::ptr::null_mut;
use std::ptr::write_bytes;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn fill_blocks(
    stream: CUstream,
    arenas: &[Arena],
    made: &mut Vec<(usize, Block)>,
) -> Result<(), String> {
    for arena in arenas {
        if arena.capacity == 0 {
            continue;
        }
        let block = if arena.kind.is_device() {
            alloc_device(stream, arena.capacity)?
        } else if arena.kind == MappedHost {
            alloc_mapped(arena.capacity)?
        } else {
            continue;
        };
        made.push((slot_of(arena.kind), block));
    }
    Ok(())
}

pub(crate) fn alloc_device(stream: CUstream, capacity: u64) -> Result<Block, String> {
    let len = usize::try_from(capacity)
        .map_err(|_| "arena exceeds address space".to_string())?;
    let dev = unsafe { malloc_async(stream, len) }.map_err(textGpu)?;
    if let Err(e) = unsafe { memset_d8_async(dev, 0, len, stream) } {
        let _ = unsafe { free_async(dev, stream) };
        return Err(textGpu(e));
    }
    Ok(Block {
        dev,
        host: null_mut(),
        len: capacity,
    })
}

pub(crate) fn alloc_mapped(capacity: u64) -> Result<Block, String> {
    let len = usize::try_from(capacity)
        .map_err(|_| "arena exceeds address space".to_string())?;
    let raw = unsafe { malloc_host(len, CU_MEMHOSTALLOC_DEVICEMAP) }
        .map_err(textGpu)?;
    let mut dev: CUdeviceptr = 0;
    if let Err(e) = unsafe { cuMemHostGetDevicePointer_v2(&mut dev, raw, 0) }
        .result()
    {
        let _ = unsafe { free_host(raw) };
        return Err(textGpu(e));
    }
    let host = raw.cast::<u8>();
    unsafe { write_bytes(host, 0, len) };
    Ok(Block { dev, host, len: capacity })
}
