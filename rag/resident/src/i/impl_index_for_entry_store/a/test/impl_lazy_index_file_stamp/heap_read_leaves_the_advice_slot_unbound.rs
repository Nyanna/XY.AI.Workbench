use crate::c::advice_slot::AdviceSlot;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;

#[test]
fn heap_read_leaves_the_advice_slot_unbound() {
    let (f, _) = openIndex(
        MockIndexOpen::new(vec![(1, 1)]),
        "advice_heap",
        OpenOptions {
            use_mmap: false,
            verify: false,
        },
    );
    f.ensure_open().unwrap();
    assert!(! f.advice_slot().is_bound());
}
