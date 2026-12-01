#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::scripted::Scripted;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option;
use std::sync::Mutex;
use std::sync::atomic::AtomicU8;
use std::vec::Vec;

impl Scripted {
    pub(crate) fn new(script: &[Option<u64>]) -> Scripted {
        Scripted {
            script: Mutex::new((script.iter().map(|s| s.map(Stamp)).collect(), None)),
            log: Mutex::new(Vec::new()),
            reads: AtomicU8::new(0),
            signal: StampSignal::new(Stamp(0)),
        }
    }
}
