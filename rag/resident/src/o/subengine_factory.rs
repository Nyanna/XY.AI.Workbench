use crate::n::engine_wiring::EngineWiring;
use crate::f::subengine::Subengine;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;
use std::result::Result;
use std::string::String;
use std::sync::Arc;

pub(crate) type SubengineFactory<D, T, E, V, R, OE> = Box<
    dyn FnOnce(
        &EngineWiring<D, T, E, V, R, OE>,
    ) -> Result<Arc<dyn Subengine>, String> + Send,
>;
