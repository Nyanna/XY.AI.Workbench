use crate::a::d_type_d::DTypeD;
use crate::a::index_id::IndexId;
use crate::c::index_segment::IndexSegment;
use crate::b::layout_layout::LayoutLayout;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::cpu_rig::cpu_rig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::segment_subengine::segmentSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::summary::summary;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::resource_kind::ResourceKind::Index as ResourceKindIndex;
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
    assert_eq!(segs[0].layout, LayoutLayout::contiguous(& [8, 4], DTypeD::F32));
    assert!(r.core.index_segments(& IndexId::new("none")).is_empty());
    r.core.activate().unwrap();
    r.core.adopt_index_segment(segmentSubengine("i1", 8192, 1)).unwrap();
    let own = r.regs.entries_of(Cpu, ResourceKindIndex);
    assert_eq!(
        summary(& own), vec![(ResourceKindIndex, None, Some("i1".to_string())),
        (ResourceKindIndex, None, Some("i2".to_string())),]
    );
    assert_eq!(r.core.index_segments(& i1).len(), 3);
}
