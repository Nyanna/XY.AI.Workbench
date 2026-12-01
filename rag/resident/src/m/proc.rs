use crate::h::op_meta::OpMeta;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;

pub(crate) type Proc<D, T, E, V, R, OE> = Processor<
    D,
    T,
    E,
    OpMeta,
    V,
    R,
    OE,
    PlannerHandle<D, T, E, V>,
>;
