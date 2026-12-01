use crate::h::launcher::Launcher;
use crate::a::reader_id::ReaderId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_swap::make_swap;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn setup_with(warm: Arc<dyn WarmUp>) -> Setup {
    let swap = make_swap();
    let reader = swap.register_reader();
    let launcher = Launcher::new(Arc::clone(&swap), reader, warm);
    Setup { swap, reader, launcher }
}
