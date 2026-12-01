use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::test_op_operation::TestOpOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::new_task_operation::new_taskOperation;
#[cfg(test)]
use crate::m::impl_follow_up_sink_for_engine_sink::b::impl_step_payload_fail::impl_step_payload_fail::tests::node_with::node_with;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn concurrent_set_output_has_single_winner() {
    let node = Arc::new(node_with(new_taskOperation()));
    let wins = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let node = Arc::clone(&node);
            let wins = Arc::clone(&wins);
            std::thread::spawn(move || {
                let value = format!("v{i}");
                match node.set_output(value.clone()) {
                    Ok(()) => {
                        wins.fetch_add(1, Ordering::SeqCst);
                    }
                    Err(back) => assert_eq!(back, value),
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(wins.load(Ordering::SeqCst), 1);
    assert!(node.output().is_some());
}
