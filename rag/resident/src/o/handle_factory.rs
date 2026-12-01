use crate::n::engine_wiring::EngineWiring;
use crate::j::subengine_handle::SubengineHandle;
use std::boxed::Box;
use std::marker::Send;
use std::ops::FnOnce;
use std::result::Result;
use std::string::String;

/// Like `SubengineFactory`, but also yields the feed steps and lane routing of the sub-engine.
pub(crate) type HandleFactory<D, T, E, V, R, OE> = Box<
    dyn FnOnce(
        &EngineWiring<D, T, E, V, R, OE>,
    ) -> Result<SubengineHandle, String> + Send,
>;
