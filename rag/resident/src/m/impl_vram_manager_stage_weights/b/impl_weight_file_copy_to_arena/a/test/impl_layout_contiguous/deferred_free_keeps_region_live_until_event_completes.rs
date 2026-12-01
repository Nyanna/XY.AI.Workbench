use crate::a::arena_kind::ArenaKind;
use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::event::Event;
use crate::h::gpu_backend_gpu::GpuBackendGpu;
use crate::e::memory_backend::MemoryBackend;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::a::impl_layout_contiguous::tests::backend_gpu::backendGpu;
use std::option::Option::Some;

#[test]
fn deferred_free_keeps_region_live_until_event_completes() {
    let Some(b) = backendGpu() else { return };
    let r = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    let (event, control) = Event::mock();
    let before = b.available(ArenaKind::Weights).unwrap();
    b.free_deferred(&r, event).unwrap();
    assert_eq!(b.available(ArenaKind::Weights).unwrap(), before);
    control.complete();
    let again = b.allocate(ArenaKind::Weights, 256, 1).unwrap();
    assert_eq!(again.offset(), r.offset());
}
