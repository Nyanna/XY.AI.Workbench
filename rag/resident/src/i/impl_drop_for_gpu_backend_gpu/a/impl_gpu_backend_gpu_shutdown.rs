use crate::a::block::Block;
use crate::f::copy_stream::CopyStream;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::a::stream_owner_gpu::StreamOwnerGpu;
use crate::a::lock::lock;
use crate::b::release_block::release_block;
use log::info;
use log::warn;
use std::iter::Iterator;
use std::option::Option;
use std::result::Result::Err;
use std::sync::RwLock;
use std::sync::RwLockWriteGuard;
use std::vec::Vec;

impl GpuBackendGpu {
    /// Idempotent; also called by `Drop`.
    pub(crate) fn shutdown(&self) {
        let mut guards: Vec<RwLockWriteGuard<'_, Option<Block>>> = self
            .blocks
            .iter()
            .map(writeGpu)
            .collect();
        let _gate = lock(&self.copy.gate);
        let blocks: Vec<Block> = guards.iter_mut().filter_map(|g| g.take()).collect();
        if blocks.is_empty() {
            return;
        }
        if self.ctx.bind_to_thread().is_err() {
            warn!(
                "gpu backend {}: context not bindable, blocks are leaked", self.ordinal
            );
            return;
        }
        if let Err(e) = self.copy.owner.synchronize() {
            warn!("gpu backend {}: copy stream synchronize failed: {e}", self.ordinal);
        }
        for block in &blocks {
            if let Err(e) = release_block(self.copy.owner.raw, block) {
                warn!("gpu backend {}: block release failed: {e}", self.ordinal);
            }
        }
        if let Err(e) = self.copy.owner.synchronize() {
            warn!("gpu backend {}: copy stream synchronize failed: {e}", self.ordinal);
        }
        info!("gpu backend {}: shut down", self.ordinal);
    }
}

pub(crate) fn writeGpu<T>(l: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    l.write().unwrap_or_else(|poisoned| poisoned.into_inner())
}
