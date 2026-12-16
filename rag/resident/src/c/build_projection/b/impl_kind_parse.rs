use crate::c::build_projection::a::kind::Kind::Bf16;
use crate::c::build_projection::a::kind::Kind;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Kind {
    pub(crate) fn parse(dtype: &str) -> Option<Kind> {
        match dtype {
            "F32" => Some(Kind::F32),
            "F16" => Some(Kind::F16),
            "BF16" => Some(Bf16),
            _ => None,
        }
    }
}
