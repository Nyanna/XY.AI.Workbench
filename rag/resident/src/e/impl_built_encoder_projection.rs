use crate::d::built_encoder::BuiltEncoder;
use crate::a::projection::Projection;
use std::option::Option;
use std::sync::Arc;

impl BuiltEncoder {
    pub(crate) fn projection(&self) -> Option<&Arc<Projection>> {
        self.projection.as_ref()
    }
}
