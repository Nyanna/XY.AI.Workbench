use crate::j::engine_payload::EnginePayload;
use crate::a::follow_up_sink::FollowUpSink;
use crate::h::op_meta::OpMeta;

pub(crate) type StepSink<D, E> = dyn FollowUpSink<OpMeta, EnginePayload<D, E>>;
