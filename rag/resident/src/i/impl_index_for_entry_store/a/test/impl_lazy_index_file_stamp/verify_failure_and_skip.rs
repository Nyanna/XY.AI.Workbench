use crate::a::access_kind::AccessKind;
use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_error::OpenError;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::open_index::openIndex;
use std::convert::Into;
use std::default::Default;
use std::option::Option::Some;

#[test]
fn verify_failure_and_skip() {
    let mut m = MockIndexOpen::new(vec![(1, 1)]);
    m.verify_err = Some("checksum".into());
    let (f, _) = openIndex(m, "verify", OpenOptions::default());
    assert!(f.ensure_open().is_err());
    let mut m = MockIndexOpen::new(vec![(1, 1)]);
    m.verify_err = Some("checksum".into());
    let (f, _) = openIndex(
        m,
        "noverify",
        OpenOptions {
            use_mmap: false,
            verify: false,
        },
    );
    assert!(f.ensure_open().is_ok());
    assert_eq!(f.access_kind().unwrap(), AccessKind::FileRead);
}
