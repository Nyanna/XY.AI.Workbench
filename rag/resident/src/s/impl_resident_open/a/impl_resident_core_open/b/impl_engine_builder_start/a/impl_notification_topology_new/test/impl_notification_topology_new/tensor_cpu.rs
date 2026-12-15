use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::b::layout_layout::LayoutLayout;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::mem_backend_cpu::MemBackendCpu;
use crate::d::tensor_ref::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use std::sync::Arc;
use std::sync::Mutex;

pub(crate) fn tensorCpu(shape: &[usize], dtype: DTypeD) -> TensorRef {
    let layout = LayoutLayout::contiguous(shape, dtype);
    let region = AccessRegion::new(
        Arc::new(MemBackendCpu(Mutex::new(vec![0; layout.byte_len()]))),
    );
    TensorRef::new(region, layout).unwrap()
}
