use crate::c::access_region::AccessRegion;
use crate::a::addr::Addr;
use crate::g::allocator_set::AllocatorSet;
use crate::a::arena_kind::ArenaKind;
use crate::a::device_block::DeviceBlock;
use crate::a::generation::Generation;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::b::region_handle::RegionHandle;
use crate::h::reserved_vram::ReservedVram;
use crate::j::vram_manager::VramManager;
use std::clone::Clone;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::OnceLock;
use crate::a::arena_kind::ArenaKind::Workspace;

/// The workspace of `sub`; its arenas must be reserved and the workspace must not be empty.
pub(crate) fn gpu_workspace_for(sub: &GpuSubengine) -> Result<GpuWorkspace, String> {
    if !sub.vram().arenas_ready() {
        return Err("the VRAM arenas are not reserved".to_string());
    }
    let reserved = sub.vram().reserved().map_err(|e| format!("{e:?}"))?;
    let region = reserved
        .regions
        .get(&Workspace)
        .cloned()
        .filter(|region| region.len() > 0)
        .ok_or_else(|| "the workspace arena is empty".to_string())?;
    let origin = RegionHandle {
        arena: Workspace,
        offset: 0,
        len: 0,
        generation: Generation(0),
    };
    let base = sub
        .backend
        .device_base(sub.info.ordinal, &origin)
        .ok_or_else(|| "the workspace arena has no device address".to_string())?;
    Ok(GpuWorkspace {
        ordinal: sub.info.ordinal,
        allocators: Arc::clone(&reserved.allocators),
        region,
        base: base.0,
        block: OnceLock::new(),
    })
}
