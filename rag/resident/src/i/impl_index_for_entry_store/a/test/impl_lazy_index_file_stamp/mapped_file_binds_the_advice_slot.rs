use crate::a::access_kind::AccessKind;
use crate::c::advice_slot::AdviceSlot;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::default::Default;

#[test]
fn mapped_file_binds_the_advice_slot() {
    let (f, _) = openIndex(MockIndexOpen::new(vec![(1, 1)]), "advice_mapped", OpenOptions::default());
    let slot = f.advice_slot();
    assert!(! slot.is_bound());
    f.ensure_open().unwrap();
    assert_eq!(f.access_kind().unwrap(), AccessKind::Mmap);
    assert!(slot.is_bound());
}
