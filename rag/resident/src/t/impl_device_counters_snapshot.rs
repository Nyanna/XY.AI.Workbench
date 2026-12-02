use crate::t::device_class::DeviceClass;
use crate::t::device_counters::DeviceCounters;
use crate::t::device_stats::DeviceStats;
use crate::t::op_class::OpClass;
use crate::t::op_class_for::op_class_for;
use crate::t::operation_kinds::OPERATION_KINDS;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::PoisonError;
use std::sync::atomic::Ordering;
use std::vec::Vec;

impl DeviceCounters {
    /// Non-zero counts, ascending by device and operation class.
    pub(crate) fn snapshot(&self) -> DeviceStats {
        let devices = self.devices.read().unwrap_or_else(PoisonError::into_inner);
        let mut ops: Vec<(DeviceClass, OpClass, u64)> = devices
            .iter()
            .flat_map(|(device, counts)| {
                OPERATION_KINDS.into_iter().zip(counts).filter_map(move |(kind, count)| {
                    let n = count.load(Ordering::Relaxed);
                    (n > 0).then(|| (*device, op_class_for(kind), n))
                })
            })
            .collect();
        ops.sort();
        DeviceStats { ops }
    }
}

#[cfg(test)]
#[path = "test/impl_device_counters_snapshot.rs"]
mod tests;
