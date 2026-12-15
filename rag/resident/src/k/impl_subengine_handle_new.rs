use crate::a::device_kind::DeviceKind;
use crate::i::feed_factory::FeedFactory;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
use crate::f::subengine::Subengine;
use crate::j::subengine_handle::SubengineHandle;
use std::option::Option::None;
use std::sync::Arc;

impl SubengineHandle {
    pub(crate) fn new(
        subengine: Arc<dyn Subengine>,
        device: DeviceKind,
        feeds: FeedFactory,
        on_finished: FinishedRouter,
    ) -> Self {
        Self {
            subengine,
            device,
            feeds,
            on_finished,
            on_aborted: None,
        }
    }
}
