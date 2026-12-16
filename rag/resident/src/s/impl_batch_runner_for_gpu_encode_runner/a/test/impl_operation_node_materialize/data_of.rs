use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput;
use crate::f::step_output::StepOutput;

pub(crate) fn data_of(input: &ChainInput) -> &StepOutput {
    match input {
        Data(d) => d,
        other => panic!("unexpected input {other:?}"),
    }
}
