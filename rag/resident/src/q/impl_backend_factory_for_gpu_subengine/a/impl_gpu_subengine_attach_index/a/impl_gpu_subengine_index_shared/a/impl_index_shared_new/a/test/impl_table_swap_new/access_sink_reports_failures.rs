use crate::c::access_region::AccessRegion;
use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::c::mock_event_control::MockEventControl;
use crate::b::region_handle::RegionHandle;
use crate::c::table_sink::TableSink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::access_sink_fn::access_sink;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::backend_table::backendTable;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::seg_table::segTable;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn access_sink_reports_failures() {
    let store = backendTable(4);
    let unresolved = AccessSink::new(Box::new(|_| None), Box::new(|| Ok(None)));
    assert!(unresolved.write_visible(& segTable(0), & [1]).is_err());
    let too_long = access_sink(&store, Box::new(|| Ok(None)));
    assert!(too_long.write_visible(& segTable(0), & [0; 8]).is_err());
    let after_fail = access_sink(&store, Box::new(|| Err("flush failed".to_string())));
    assert_eq!(
        after_fail.write_visible(& segTable(0), & [1]), Err("flush failed".to_string())
    );
    let (event, control) = Event::mock();
    control.fail("copy failed");
    let failed_event = access_sink(&store, Box::new(move || Ok(Some(event.clone()))));
    assert!(failed_event.write_visible(& segTable(0), & [1]).is_err());
}
