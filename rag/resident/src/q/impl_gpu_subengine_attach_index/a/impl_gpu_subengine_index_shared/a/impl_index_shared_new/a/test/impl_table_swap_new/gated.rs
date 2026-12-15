use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;

pub(crate) struct Gated {
    pub(crate) warm: Arc<GatedWarmUp>,
    pub(crate) entered: Receiver<()>,
    pub(crate) open: Sender<()>,
    pub(crate) launcher: Arc<Launcher>,
    pub(crate) lane: Arc<RecordingLane>,
}
