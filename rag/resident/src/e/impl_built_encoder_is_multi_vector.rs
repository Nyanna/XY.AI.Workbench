use crate::d::built_encoder::BuiltEncoder;

impl BuiltEncoder {
    pub(crate) fn is_multi_vector(&self) -> bool {
        self.multi_vector
    }
}
