#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::counter_weight::COUNTERWeight;
use std::path::PathBuf;
use std::sync::atomic::Ordering;

pub(crate) fn temp_pathWeight() -> PathBuf {
    let n = COUNTERWeight.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir()
        .join(format!("weight_source_{}_{}.safetensors", std::process::id(), n))
}
