use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::fake_index_manager::FakeIndexManager;
use crate::d::index::Index;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::manager_manager::managerManager;

#[test]
fn run_cycle_returns_value_without_activation() {
    let m = managerManager();
    m.attach(FakeIndexManager::arc(2));
    let n = m.run_cycle("sweep", |i| i.stamps().len()).unwrap();
    assert_eq!(n, 2);
}
