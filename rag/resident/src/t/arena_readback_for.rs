use crate::a::arena_kind::ArenaKind;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::p::gpu_subengine::GpuSubengine;
use crate::t::arena_readback::ArenaReadback;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
/// Readback over the reserved IndexSegments arena of `sub`.
pub(crate) fn arena_readback_for(sub: &GpuSubengine) -> Result<ArenaReadback, String> {
    let region = sub
        .vram()
        .arena_region(ArenaKind::IndexSegments)
        .ok_or_else(|| "the IndexSegments arena is not reserved".to_string())?;
    let origin = RegionHandle {
        arena: ArenaKind::IndexSegments,
        offset: 0,
        len: 0,
        generation: Generation(0),
    };
    let base = sub
        .backend
        .device_base(sub.info.ordinal, &origin)
        .ok_or_else(|| "the IndexSegments arena has no device address".to_string())?;
    Ok(ArenaReadback {
        region,
        base: base.0,
    })
}
