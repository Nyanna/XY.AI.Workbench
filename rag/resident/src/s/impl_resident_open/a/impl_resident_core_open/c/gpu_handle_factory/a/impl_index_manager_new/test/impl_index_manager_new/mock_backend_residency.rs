use crate::a::reconcile_summary::ReconcileSummary;
use std::collections::HashSet;
use std::default::Default;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

#[derive(Default)]
pub(crate) struct MockBackendResidency {
    pub(crate) ensure_calls: AtomicUsize,
    pub(crate) reconcile_calls: AtomicUsize,
    pub(crate) shutdown_calls: AtomicUsize,
    pub(crate) gap_units: AtomicUsize,
    pub(crate) shutdown_count: AtomicUsize,
    pub(crate) resident: Mutex<HashSet<u64>>,
    pub(crate) pending: AtomicBool,
    pub(crate) fail_ensure: AtomicBool,
    pub(crate) fail_shutdown: AtomicBool,
    pub(crate) panic_in_ensure: AtomicBool,
    pub(crate) reconcile_result: Mutex<Option<Result<Option<ReconcileSummary>, String>>>,
    pub(crate) block: Mutex<Option<(Sender<()>, Receiver<()>)>>,
}
