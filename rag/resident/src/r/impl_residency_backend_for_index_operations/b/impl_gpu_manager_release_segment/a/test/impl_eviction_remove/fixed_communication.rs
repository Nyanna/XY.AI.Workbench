use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::dir_communication::DirCommunication;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_communication::SLOT_BYTESCommunication;
use crate::f::segment_binding::SegmentBinding;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_communication::regionCommunication;
use std::convert::From;
use std::sync::Arc;

pub(crate) fn fixedCommunication(dir: &mut DirCommunication, id: u64, generation: u64, base: u64, slots: u32) -> SegmentSpec {
    let view = SegmentView::new(
        regionCommunication(u64::from(slots) * SLOT_BYTESCommunication),
        slots,
        SlotClass::C32,
        4,
        DTypeD::F32,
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
