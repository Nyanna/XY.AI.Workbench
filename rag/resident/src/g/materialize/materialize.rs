use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::e::device_result::DeviceResult;
use crate::a::host_buffer::HostBuffer;
use crate::b::layout_layout::LayoutLayout;
use crate::g::materialize::a::materialization::Materialization;
use crate::c::materialize_error::MaterializeError;
use crate::f::materialized::Materialized;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::g::materialize::a::materialization::Materialization::KeepOnDevice;
use crate::g::materialize::a::materialization::Materialization::ToHost;
use crate::f::materialized::Materialized::Device;
use crate::f::materialized::Materialized::Host;
use std::clone::Clone;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

/// Executes the flag. Synchronous; blocks only for the duration of the region read.
pub(crate) fn materialize(
    flag: Materialization,
    result: DeviceResult,
) -> Result<Materialized, MaterializeError> {
    match flag {
        KeepOnDevice => Ok(Device(result)),
        ToHost => {
            let src = result.tensor();
            let start = src.offset_bytes();
            let span = src.end_bytes() - start;
            let mut buf = vec![0u8; span];
            if span > 0 {
                src.region().read(start, &mut buf)?;
            }
            let region = AccessRegion::new(Arc::new(HostBuffer::new(buf)));
            let t = TensorRef::new(region, src.layout().clone())?;
            Ok(Host(t))
        }
    }
}

#[cfg(test)]
#[path = "test/materialize.rs"]
mod tests;
