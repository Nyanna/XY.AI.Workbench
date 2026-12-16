use crate::c::index_segment::IndexSegment;
use crate::h::queue_registrations::QueueRegistrations;
use crate::g::registration::Registration;
use crate::a::resource_kind::ResourceKind;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::rig_subengine::RigSubengine;
use crate::f::subengine::Subengine;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::gpu_rig_fn::gpu_rig;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::segment_subengine::segmentSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::summary::summary;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use std::ops::Fn;

#[test]
fn equal_inputs_give_equal_registrations() {
    let build = || {
        let r = gpu_rig();
        r.core.adopt_scorer();
        r.core.adopt_index_segment(segmentSubengine("i", 0, 2)).unwrap();
        r.core.adopt_index_segment(segmentSubengine("j", 0, 2)).unwrap();
        r.core.activate().unwrap();
        (
            summary(&r.regs.entries(Gpu)),
            summary(&r.regs.entries(Shared)),
        )
    };
    assert_eq!(build(), build());
}
