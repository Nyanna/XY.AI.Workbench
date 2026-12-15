use crate::a::d_type_d::DTypeD;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::e::lazy_index::LazyIndex;
use crate::g::managed_index::ManagedIndex;
use crate::d::reference_index::ReferenceIndex;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn managed_index_follows_the_manager() {
    let manager = Arc::new(IndexManager::new(IndexId::new("test")));
    let lazy = ManagedIndex::new(Arc::clone(&manager));
    assert!(lazy.get().is_err());
    let index = ReferenceIndex::new_shared(DTypeD::F32);
    manager.attach(Arc::clone(&index) as Arc<dyn Index>);
    let got = lazy.get().unwrap();
    assert_eq!(Arc::as_ptr(& got) as * const u8, Arc::as_ptr(& index) as * const u8);
    let again = lazy.get().unwrap();
    assert_eq!(Arc::as_ptr(& got) as * const u8, Arc::as_ptr(& again) as * const u8);
}
