use crate::e::entry_store::EntryStore;
use crate::b::index_header::IndexHeader;
use crate::a::stamp::Stamp;

impl EntryStore {
    pub(crate) fn header(&self) -> IndexHeader {
        self.header.with_max_stamp(self.max_stamp().map_or(0, |s| s.0))
    }
}
