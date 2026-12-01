use crate::a::name::Name;
use std::convert::AsRef;
use std::convert::From;
use std::sync::Arc;

impl Name {
    pub(crate) fn new(s: impl AsRef<str>) -> Self {
        Name(Arc::from(s.as_ref()))
    }
}
