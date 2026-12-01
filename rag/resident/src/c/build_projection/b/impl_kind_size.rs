use crate::c::build_projection::a::kind::Kind;

impl Kind {
    pub(crate) fn size(self) -> usize {
        match self {
            Kind::F32 => 4,
            Kind::F16 | Kind::Bf16 => 2,
        }
    }
}
