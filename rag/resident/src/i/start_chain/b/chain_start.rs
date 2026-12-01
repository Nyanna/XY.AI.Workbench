use crate::i::start_chain::a::chain_node::ChainNode;
use crate::h::collector_chain::CollectorChain;
use std::option::Option;

pub(crate) struct ChainStart<O, D, E> {
    /// `None` iff the chain is empty.
    pub(crate) first: Option<ChainNode<O, D, E>>,
    pub(crate) collector: CollectorChain,
}
