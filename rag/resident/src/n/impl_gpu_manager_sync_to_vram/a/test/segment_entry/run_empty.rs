#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::dev_buf::DevBuf;
use crate::d::event::Event;
use crate::d::gpu_kernel_error::GpuKernelError;
use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::rig_gpu::RigGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::sentinel::SENTINEL;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::table::Table;
use std::mem::drop;
use std::ops::Index;
use std::option::Option::None;

pub(crate) fn run_empty<const DIM: usize>(rig: &mut RigGpu<DIM>, fused: bool) {
        let ring = DevBuf::zeroed(&rig.ctx, 16);
        let query = DevBuf::from_slice(&rig.ctx, &[1.0f32; DIM]);
        let out = DevBuf::from_slice(&rig.ctx, &[SENTINEL; 4]);
        let p = rig.params(&ring, None, &query, &out, (4, 9, 0, 1));
        let ev = rig.launch(fused, &p).unwrap();
        drop(ev);
        rig.wait_by_spinning();
        assert_eq!(rig.block_ctr.read::< u32 > (1) [0], 0);
        assert_eq!(out.read::< f32 > (4), vec![SENTINEL; 4]);
    }
