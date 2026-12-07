use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_slot::ResourceSlot;
use crate::g::subengine_loop::SubengineLoop;
use crate::h::feed_step::FeedStep;
use crate::i::feed_factory::FeedFactory;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fx_lane::FxLane;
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
