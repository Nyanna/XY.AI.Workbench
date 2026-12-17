use crate::c::encoder::Encoder;
use crate::d::loaded_encoder::LoadedEncoder;

impl LoadedEncoder {
    pub(crate) fn encoder(&self) -> &Encoder {
        &self.encoder
    }
}
