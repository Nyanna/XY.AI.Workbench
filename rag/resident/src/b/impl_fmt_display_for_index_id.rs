use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::index_id::IndexId;
use std::fmt;

impl Display for IndexId {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.write_str(&self.0)
    }
}
