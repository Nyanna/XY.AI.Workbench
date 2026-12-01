use crate::j::impl_step_payload_finish::a::advance_error::AdvanceError;
use crate::g::operation_node::OperationNode;
use crate::a::resource_kind::ResourceKind;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::claimed_task_operation::claimed_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::handler_operation::handlerOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::string::ToString;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn shared_handler_can_serve_several_nodes_concurrently() {
    let shared = handlerOperation(|out, task| {
        vec![
            OperationNode::new(TaskId(1), TestOpOperation::new(ResourceKind::Scorer), out.len() as
            u32, false, task.clone(),)
        ]
    });
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                let node = node_with(claimed_taskOperation()).with_continuation(shared);
                node.set_output("abc".to_string()).unwrap();
                let next = node.advance().unwrap();
                assert_eq!(* next[0].input(), 3);
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
}
