use crate::a::execution_environment::ExecutionEnvironment;
use crate::i::feed_factory::FeedFactory;
use crate::h::feed_step::FeedStep;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use std::boxed::Box;
use std::clone::Clone;
use std::convert::Into;
use std::option::Option::Some;
use std::sync::Arc;

pub(crate) fn lane_feeds(fx: &FxLane) -> FeedFactory {
    let feed = Arc::new(SubengineLoop::new(
        Arc::clone(&fx.own),
        Some(Arc::clone(&fx.shared)),
        Arc::clone(&fx.registry),
        vec![ResourceSlot {
            key: "lanes".into(),
            requirements: ResourceRequirements::new(ResourceKind::Encoder, ExecutionEnvironment::Any),
        }],
        Arc::new(|_| Some("lanes".into())),
        Arc::new(|meta| meta.allowed),
        Arc::new(|_| panic!("the lane fixture is already initialized")),
    ));
    Arc::new(move || vec![Box::new(Arc::clone(&feed)) as Box<dyn FeedStep>])
}
