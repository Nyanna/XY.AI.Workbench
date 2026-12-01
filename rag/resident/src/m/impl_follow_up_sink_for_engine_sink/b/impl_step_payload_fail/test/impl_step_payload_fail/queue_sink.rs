#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::payload_step::PayloadStep;
use crate::d::queue::Queue;

pub(crate) struct QueueSink {
    pub(crate) queue: Queue<u32, PayloadStep, (), ()>,
}
