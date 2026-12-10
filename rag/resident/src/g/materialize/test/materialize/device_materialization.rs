use crate::c::access_region::AccessRegion;
#[cfg(test)]
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::e::device_result::DeviceResult;
use crate::b::layout::Layout;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
#[cfg(test)]
use crate::g::materialize::materialize::tests::handle_materialization::handleMaterialization;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn deviceMaterialization(backend: &Arc<CountingMaterialization>, layout: Layout) -> DeviceResult {
    let region = AccessRegion::new(backend.clone());
    DeviceResult::new(handleMaterialization(), TensorRef::new(region, layout).unwrap())
}
