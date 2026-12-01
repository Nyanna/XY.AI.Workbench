use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;

impl Materialized {
    pub(crate) fn is_host(&self) -> bool {
        matches!(self, Materialized::Host(_))
    }
}
