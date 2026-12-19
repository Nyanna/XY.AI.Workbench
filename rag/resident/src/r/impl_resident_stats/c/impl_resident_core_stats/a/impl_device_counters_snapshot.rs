use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::b::operation_kinds::OPERATION_KINDS;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::PoisonError;
use std::sync::atomic::Ordering::Relaxed;
use std::vec::Vec;
impl DeviceCounters {
    /// Non-zero counts, ascending by device and operation class.
    pub(crate) fn snapshot(&self) -> DeviceStats {
        let devices = self.devices.read().unwrap_or_else(PoisonError::into_inner);
        let mut ops: Vec<(DeviceClass, OpClass, u64)> = devices
            .iter()
            .flat_map(|(device, counts)| {
                OPERATION_KINDS
                    .into_iter()
                    .zip(counts)
                    .filter_map(move |(kind, count)| {
                        let n = count.load(Relaxed);
                        (n > 0).then(|| (*device, op_class_for(kind), n))
                    })
            })
            .collect();
        ops.sort();
        DeviceStats { ops }
    }
}
/// Public class of an operation kind.
pub(crate) fn op_class_for(kind: OperationKind) -> OpClass {
    match kind {
        OperationKind::Tokenization => OpClass::Tokenization,
        OperationKind::Chunking => OpClass::Chunking,
        OperationKind::Embedding => OpClass::Embedding,
        OperationKind::Pooling => OpClass::Pooling,
        OperationKind::L2Normalization => OpClass::L2Normalization,
        OperationKind::Similarity => OpClass::Similarity,
        OperationKind::TopK => OpClass::TopK,
        OperationKind::IndexWrite => OpClass::IndexWrite,
        OperationKind::Inference => OpClass::Inference,
        OperationKind::DeviceToRam => OpClass::DeviceToRam,
    }
}
