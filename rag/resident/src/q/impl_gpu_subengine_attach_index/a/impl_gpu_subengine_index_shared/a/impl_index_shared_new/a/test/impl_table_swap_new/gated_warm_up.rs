use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

/// The first call announces itself, waits for the gate, then behaves as configured.
pub(crate) struct GatedWarmUp {
    pub(crate) calls: AtomicUsize,
    pub(crate) first: FirstCall,
    pub(crate) entered: Mutex<Sender<()>>,
    pub(crate) gate: Mutex<Receiver<()>>,
}
