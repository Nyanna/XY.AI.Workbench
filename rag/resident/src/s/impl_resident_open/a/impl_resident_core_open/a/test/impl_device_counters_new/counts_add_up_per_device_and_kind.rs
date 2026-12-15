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
use crate::a::device_class::DeviceClass::Cpu;
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::a::operation_kind::OperationKind::Similarity;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::operation_kind::OperationKind::TopK;
use std::thread::spawn;

#[test]
fn counts_add_up_per_device_and_kind() {
    let counters = Arc::new(DeviceCounters::new());
    assert_eq!(counters.snapshot(), DeviceStats::default());
    let workers: Vec<_> = (0..4)
        .map(|_| {
            let counters = Arc::clone(&counters);
            spawn(move || {
                for _ in 0..100 {
                    counters.add(Cpu, Embedding, 1);
                }
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    counters.add(Gpu(1), Similarity, 3);
    counters.add(Cpu, Tokenization, 2);
    counters.add(Gpu(0), TopK, 0);
    assert_eq!(
        counters.snapshot().ops,
        vec![
            (DeviceClass::Cpu, OpClass::Tokenization, 2),
            (DeviceClass::Cpu, OpClass::Embedding, 400),
            (DeviceClass::Gpu(1), OpClass::Similarity, 3),
        ]
    );
}
