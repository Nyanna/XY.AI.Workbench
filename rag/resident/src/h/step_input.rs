use crate::g::chain_input::ChainInput;
use crate::a::output_handle::OutputHandle;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput::TextPair;
use crate::g::chain_input::ChainInput::Upstream;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use crate::g::chain_input::ChainInput::{File, FileWrite};
/// Data a step reads: its own input or the output of its predecessor. `None` while the
/// predecessor has no output and for text pairs.
pub(crate) fn step_input(input: &ChainInput) -> Option<&StepOutput> {
    match input {
        Data(output) => Some(output),
        Upstream(handle) => handle.get(),
        FileWrite(handle, _) => handle.get(),
        TextPair(..) | File(_) => None,
    }
}
