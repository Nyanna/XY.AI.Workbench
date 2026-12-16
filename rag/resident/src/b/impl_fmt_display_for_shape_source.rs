use crate::a::shape_source::ShapeSource;
use std::fmt;

impl fmt::Display for ShapeSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShapeSource::Query(i) => write!(f, "query {i}"),
            ShapeSource::Slot(i) => write!(f, "slot {i}"),
            ShapeSource::Doc => write!(f, "doc"),
        }
    }
}
