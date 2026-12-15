use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::device_kind::DeviceKind as DeviceClass;

impl ModelDescriptor {
    pub(crate) fn compute_dtype(&self, class: DeviceClass) -> DTypeD {
        self.compute_dtypes.for_device(class)
    }
}

#[cfg(test)]
#[path = "test/impl_model_descriptor_compute_dtype.rs"]
mod tests;
