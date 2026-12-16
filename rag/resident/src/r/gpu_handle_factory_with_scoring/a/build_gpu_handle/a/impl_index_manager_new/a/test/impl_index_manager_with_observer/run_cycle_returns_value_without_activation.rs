use crate::a::entry_id::EntryId;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::a::stamp::Stamp;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;

#[test]
fn run_cycle_returns_value_without_activation() {
    let m = managerManager();
    m.attach(FakeIndexManager::arc(2));
    let n = m.run_cycle("sweep", |i| i.stamps().len()).unwrap();
    assert_eq!(n, 2);
}
