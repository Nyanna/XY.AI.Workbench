use crate::d::built_encoder::BuiltEncoder;
use crate::c::encoder::Encoder;

impl BuiltEncoder {
    pub(crate) fn into_encoder(self) -> Encoder {
        self.encoder
    }
}
