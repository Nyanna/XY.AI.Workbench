use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::first_call::FirstCall;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated::Gated;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_with::setup_with;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc;
use std::sync::mpsc::channel;

pub(crate) fn gated(first: FirstCall) -> Gated {
    let (entered_tx, entered) = channel();
    let (open, gate_rx) = channel();
    let warm = Arc::new(GatedWarmUp {
        calls: AtomicUsize::new(0),
        first,
        entered: Mutex::new(entered_tx),
        gate: Mutex::new(gate_rx),
    });
    let s = setup_with(Arc::clone(&warm) as Arc<dyn WarmUp>);
    publish(&s.swap);
    Gated {
        warm,
        entered,
        open,
        launcher: Arc::new(s.launcher),
        lane: Arc::new(RecordingLane::default()),
    }
}
