use crate::a::variant::Variant;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn variant(dim: u32) -> Variant {
    Variant {
        dim: Some(dim),
        tile: None,
    }
}
