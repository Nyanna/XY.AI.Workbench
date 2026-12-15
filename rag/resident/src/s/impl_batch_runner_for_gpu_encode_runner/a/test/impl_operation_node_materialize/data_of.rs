use crate::g::chain_input::ChainInput;
use crate::f::step_output::StepOutput;
use crate::g::chain_input::ChainInput::Data;

pub(crate) fn data_of(input: &ChainInput) -> &StepOutput {
    match input {
        Data(d) => d,
        other => panic!("unexpected input {other:?}"),
    }
}
