#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::context_type::Context;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::payload_step::PayloadStep;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct RecordingSink {
    pub(crate) context: Arc<Context>,
    pub(crate) items: Mutex<Vec<(Option<u32>, PayloadStep)>>,
    pub(crate) open_at_submit: Mutex<Vec<usize>>,
}
