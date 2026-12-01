use crate::c::access_region::AccessRegion;
use crate::d::tensor_ref::TensorRef;

impl TensorRef {
    pub(crate) fn region(&self) -> &AccessRegion {
        &self.region
    }
}
