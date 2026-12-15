use crate::c::access_region::AccessRegion;
use crate::g::materialize::materialize::tests::counting_materialization::CountingMaterialization;
use crate::e::device_result::DeviceResult;
use crate::b::layout_layout::LayoutLayout;
use crate::b::region_handle::RegionHandle;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::materialize::tests::handle_materialization::handleMaterialization;
use std::clone::Clone;
use std::sync::Arc;

pub(crate) fn deviceMaterialization(backend: &Arc<CountingMaterialization>, layout: LayoutLayout) -> DeviceResult {
    let region = AccessRegion::new(backend.clone());
    DeviceResult::new(handleMaterialization(), TensorRef::new(region, layout).unwrap())
}
