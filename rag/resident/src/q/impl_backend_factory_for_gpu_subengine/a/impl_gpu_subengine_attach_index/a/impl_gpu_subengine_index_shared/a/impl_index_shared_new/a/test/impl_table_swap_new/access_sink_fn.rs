use crate::c::access_region::AccessRegion;
use crate::f::access_sink::AccessSink;
use crate::d::event::Event;
use crate::b::region_backend::RegionBackend;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::vec_backend::VecBackend;
use std::boxed::Box;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

pub(crate) fn access_sink(
    backend: &Arc<VecBackend>,
    after_write: Box<dyn Fn() -> Result<Option<Event>, String> + Send + Sync>,
) -> AccessSink {
    let backend = Arc::clone(backend);
    AccessSink::new(
        Box::new(move |_| Some(
            AccessRegion::new(Arc::clone(&backend) as Arc<dyn RegionBackend>),
        )),
        after_write,
    )
}
