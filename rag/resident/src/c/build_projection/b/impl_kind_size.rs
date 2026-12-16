use crate::c::build_projection::a::kind::Kind::Bf16;
use crate::c::build_projection::a::kind::Kind;

impl Kind {
    pub(crate) fn size(self) -> usize {
        match self {
            Kind::F32 => 4,
            Kind::F16 | Bf16 => 2,
        }
    }
}
