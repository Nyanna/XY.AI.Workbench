use crate::o::handle_factory::HandleFactory;
use crate::f::subengine::Subengine;
use crate::o::subengine_factory::SubengineFactory;
use crate::j::subengine_handle::SubengineHandle;
use std::string::String;
use std::sync::Arc;

pub(crate) enum SubengineSpec<D, T, E, V, R, OE> {
    Ready(Arc<dyn Subengine>),
    ReadyHandle(SubengineHandle),
    Factory(String, SubengineFactory<D, T, E, V, R, OE>),
    HandleFactory(String, HandleFactory<D, T, E, V, R, OE>),
}
