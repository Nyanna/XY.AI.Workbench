use crate::a::device_kind::DeviceKind;
use crate::i::feed_factory::FeedFactory;
use crate::g::finished_router::FinishedRouter;
use crate::f::subengine::Subengine;
use std::option::Option;
use std::sync::Arc;

pub(crate) struct SubengineHandle {
    pub(crate) subengine: Arc<dyn Subengine>,
    pub(crate) device: DeviceKind,
    pub(crate) feeds: FeedFactory,
    pub(crate) on_finished: FinishedRouter,
    pub(crate) on_aborted: Option<FinishedRouter>,
}

#[cfg(test)]
#[path = "test/subengine_handle.rs"]
mod tests;
