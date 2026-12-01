use crate::a::addr::Addr;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::dir_hit::DirHit;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::slot_bytes_hit::SLOT_BYTESHit;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_index_services_new::a::impl_manifest_store_new::impl_manifest_store_new::tests::region_hit::regionHit;
use std::convert::From;
use std::sync::Arc;

pub(crate) fn fixedHit(dir: &mut DirHit, id: u64, generation: u64, base: u64, slots: u32) -> SegmentSpec {
    let view = SegmentView::new(
        regionHit(u64::from(slots) * SLOT_BYTESHit),
        slots,
        SlotClass::C32,
        4,
        DType::F32,
        Generation(generation),
        )
        .unwrap();
    let spec = SegmentSpec::from_view(SegmentId(id), &view, Addr(base)).unwrap();
    dir.0
        .insert(
            SegmentId(id),
            SegmentBinding {
                assignment: Arc::new(SlotAssignment::fixed(&view, Addr(base)).unwrap()),
                states: Arc::new(SlotStates::new(&view)),
            },
        );
    spec
}
