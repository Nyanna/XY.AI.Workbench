use crate::b::batch_info::BatchInfo;
use crate::j::engine_payload::EnginePayload;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;
use std::sync::Arc;

/// Derives the batch information of a follow-up step from its payload.
pub(crate) type BatchProbe<D, E> = Arc<
    dyn Fn(&EnginePayload<D, E>) -> Option<BatchInfo> + Send + Sync,
>;
