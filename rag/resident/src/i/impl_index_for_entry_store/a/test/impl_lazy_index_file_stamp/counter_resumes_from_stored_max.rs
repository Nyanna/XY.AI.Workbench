use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::a::stamp_error::StampError;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn counter_resumes_from_stored_max() {
    let mut m = MockIndexOpen::new(vec![(1, 5)]);
    m.stored_max = Some(20);
    let (f, _) = openIndex(m, "resume", OpenOptions::default());
    assert_eq!(f.stamp_counter().unwrap().next().unwrap().0, 21);
}
