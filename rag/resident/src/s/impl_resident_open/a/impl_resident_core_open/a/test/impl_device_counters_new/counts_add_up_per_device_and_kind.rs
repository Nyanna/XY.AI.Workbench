use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn counts_add_up_per_device_and_kind() {
    let counters = Arc::new(DeviceCounters::new());
    assert_eq!(counters.snapshot(), DeviceStats::default());
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let counters = Arc::clone(&counters);
            thread::spawn(move || {
                for _ in 0..100 {
                    counters.add(DeviceClass::Cpu, OperationKind::Embedding, 1);
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    counters.add(DeviceClass::Gpu(1), OperationKind::Similarity, 3);
    counters.add(DeviceClass::Cpu, OperationKind::Tokenization, 2);
    counters.add(DeviceClass::Gpu(0), OperationKind::TopK, 0);
    assert_eq!(
        counters.snapshot().ops,
        vec![
            (DeviceClass::Cpu, OpClass::Tokenization, 2),
            (DeviceClass::Cpu, OpClass::Embedding, 400),
            (DeviceClass::Gpu(1), OpClass::Similarity, 3),
        ]
    );
}
