use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::context_context::ContextContext;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::payload_step::PayloadStep;
use std::option::Option;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct RecordingSink {
    pub(crate) context: Arc<ContextContext>,
    pub(crate) items: Mutex<Vec<(Option<u32>, PayloadStep)>>,
    pub(crate) open_at_submit: Mutex<Vec<usize>>,
}
