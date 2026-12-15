use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::b::operation_kinds::OPERATION_KINDS;
use crate::a::operation_kind::OperationKind;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::PoisonError;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use std::sync::atomic::Ordering::Relaxed;

impl DeviceCounters {
    /// Adds `n` executed operations of `kind` on `device`.
    pub(crate) fn add(&self, device: DeviceClass, kind: OperationKind, n: u64) {
        let Some(slot) = OPERATION_KINDS.iter().position(|k| *k == kind) else {
            return;
        };
        {
            let devices = self.devices.read().unwrap_or_else(PoisonError::into_inner);
            if let Some(counts) = devices.get(&device) {
                counts[slot].fetch_add(n, Relaxed);
                return;
            }
        }
        let mut devices = self.devices.write().unwrap_or_else(PoisonError::into_inner);
        let counts = devices.entry(device).or_insert_with(|| {
            OPERATION_KINDS.iter().map(|_| AtomicU64::new(0)).collect::<Vec<_>>()
        });
        counts[slot].fetch_add(n, Relaxed);
    }
}
