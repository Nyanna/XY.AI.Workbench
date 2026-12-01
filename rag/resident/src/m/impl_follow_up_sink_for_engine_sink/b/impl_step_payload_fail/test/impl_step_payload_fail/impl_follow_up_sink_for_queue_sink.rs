use crate::a::follow_up_sink::FollowUpSink;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::payload_step::PayloadStep;
use crate::d::queue::Queue;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::queue_sink::QueueSink;
use crate::i::step_payload::StepPayload;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_step::TestOpStep;
use crate::c::ticket::Ticket;
use std::option::Option;

impl FollowUpSink<u32, PayloadStep> for QueueSink {
    fn submit(&self, placement: Option<u32>, payload: PayloadStep) {
        self.queue.push(placement.unwrap_or(u32::MAX), payload);
    }
}
