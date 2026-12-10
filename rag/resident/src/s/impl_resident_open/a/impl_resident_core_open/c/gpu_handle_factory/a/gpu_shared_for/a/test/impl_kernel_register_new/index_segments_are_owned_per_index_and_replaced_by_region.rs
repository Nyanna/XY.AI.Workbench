use crate::a::d_type::DType;
use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::b::layout::Layout;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::segment_subengine::segmentSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::summary::summary;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn index_segments_are_owned_per_index_and_replaced_by_region() {
    let r = cpu_rig();
    let i1 = IndexId::new("i1");
    r.core.adopt_index_segment(segmentSubengine("i1", 0, 2)).unwrap();
    r.core.adopt_index_segment(segmentSubengine("i1", 4096, 2)).unwrap();
    r.core.adopt_index_segment(segmentSubengine("i2", 0, 2)).unwrap();
    r.core.adopt_index_segment(segmentSubengine("i1", 0, 8)).unwrap();
    let segs = r.core.index_segments(&i1);
    assert_eq!(segs.len(), 2);
    assert_eq!(segs[0].layout, Layout::contiguous(& [8, 4], DType::F32));
    assert!(r.core.index_segments(& IndexId::new("none")).is_empty());
    r.core.activate().unwrap();
    r.core.adopt_index_segment(segmentSubengine("i1", 8192, 1)).unwrap();
    let own = r.regs.entries_of(QueueKind::Cpu, ResourceKind::Index);
    assert_eq!(
        summary(& own), vec![(ResourceKind::Index, None, Some("i1".to_string())),
        (ResourceKind::Index, None, Some("i2".to_string())),]
    );
    assert_eq!(r.core.index_segments(& i1).len(), 3);
}
