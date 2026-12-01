use crate::e::lane::Lane;
use crate::b::stream_backend::StreamBackend;
use std::option::Option;

impl Lane {
    pub(crate) fn stream(&self) -> Option<&dyn StreamBackend> {
        self.stream.as_deref()
    }
}
