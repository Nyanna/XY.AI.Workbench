use crate::a::shape_source::ShapeSource::Doc;
use crate::a::shape_source::ShapeSource::Query;
use crate::a::shape_source::ShapeSource::Slot;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::shape_source::ShapeSource;
use std::fmt;

impl Display for ShapeSource {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Query(i) => write!(f, "query {i}"),
            Slot(i) => write!(f, "slot {i}"),
            Doc => write!(f, "doc"),
        }
    }
}
