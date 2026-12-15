use crate::g::operation_node::OperationNode;
use crate::f::task::Task;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::test_op_operation::TestOpOperation;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::new_task_operation::new_taskOperation;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::impl_operation_node_materialize::tests::node_with::node_with;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::Ordering;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_set_output_has_single_winner() {
    let node = Arc::new(node_with(new_taskOperation()));
    let wins = Arc::new(AtomicUsize::new(0));
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let node = Arc::clone(&node);
            let wins = Arc::clone(&wins);
            spawn(move || {
                let value = format!("v{i}");
                match node.set_output(value.clone()) {
                    Ok(()) => {
                        wins.fetch_add(1, SeqCst);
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
