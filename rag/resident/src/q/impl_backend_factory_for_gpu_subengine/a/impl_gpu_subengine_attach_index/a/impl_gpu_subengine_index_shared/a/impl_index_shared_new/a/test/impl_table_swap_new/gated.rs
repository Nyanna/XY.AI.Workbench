#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::gated_warm_up::GatedWarmUp;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use std::sync::Arc;
use std::sync::mpsc;

pub(crate) struct Gated {
    pub(crate) warm: Arc<GatedWarmUp>,
    pub(crate) entered: mpsc::Receiver<()>,
    pub(crate) open: mpsc::Sender<()>,
    pub(crate) launcher: Arc<Launcher>,
    pub(crate) lane: Arc<RecordingLane>,
}
