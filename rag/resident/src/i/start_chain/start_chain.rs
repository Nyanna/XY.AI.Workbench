use crate::g::chain_input::ChainInput;
use crate::f::chain_kind::ChainKind;
use crate::i::start_chain::b::chain_plan::ChainPlan;
use crate::i::start_chain::b::chain_start::ChainStart;
use crate::h::collector_chain::CollectorChain;
use crate::a::embedding_input::EmbeddingInput;
use crate::d::embedding_task::EmbeddingTask;
use crate::b::has_operation_kind::HasOperationKind;
use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::g::operation_node::OperationNode;
use crate::d::ram_data::RamData;
use crate::g::slot_chain::SlotChain;
use crate::i::start_chain::a::step_factory::StepFactory;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::i::start_chain::c::build_node::build_node::build_node;
use std::clone::Clone;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::TextList;
use crate::f::chain_kind::ChainKind::Embedding;
use crate::f::chain_kind::ChainKind::Inference;
use crate::f::chain_kind::ChainKind::Similarity;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use crate::g::chain_input::ChainInput::TextPair;

/// Builds only the first node of the chain and the collector for its result.
pub(crate) fn start_chain<O, D, E>(
    kind: ChainKind,
    steps: Vec<StepFactory<O, E>>,
    context: Arc<TaskContext<E>>,
    task: Task<D, StepOutput, E>,
) -> ChainStart<O, D, E>
where
    O: HasResourceRequirements + HasOperationKind + Send + Sync + 'static,
    D: Send + 'static,
    E: Send + Sync + 'static,
{
    let (input0, texts) = match &kind {
        Embedding(embedding) => {
            let texts = embedding.input.texts().to_vec();
            let count = texts.len();
            (Data(Ram(TextList(texts))), count)
        }
        Similarity { queries, .. } => {
            let flat: Vec<f32> = queries.iter().flatten().copied().collect();
            (Data(Ram(Floats(flat))), 0)
        }
        Inference { query, passage } => {
            (TextPair(query.clone(), passage.clone()), 0)
        }
    };
    let slot: SlotChain = Arc::new(Mutex::new(None));
    let collector = CollectorChain {
        slot: slot.clone(),
        kind,
        task_id: context.id(),
        texts,
    };
    let plan = Arc::new(ChainPlan { steps, context, slot });
    let first = build_node(&plan, 0, input0, task);
    ChainStart { first, collector }
}
