use crate::d::lazy_index_file::LazyIndexFile;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::mock_index_open::MockIndexOpen;
use crate::a::open_options::OpenOptions;
#[cfg(test)]
use crate::i::impl_index_for_entry_store::a::impl_lazy_index_file_stamp::tests::temp_file_index::temp_fileIndex;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn openIndex(mock: MockIndexOpen, name: &str, options: OpenOptions) -> (LazyIndexFile, Arc<MockIndexOpen>) {
    let mock = Arc::new(mock);
    let file = LazyIndexFile::new(temp_fileIndex(name), mock.clone(), options);
    (file, mock)
}
