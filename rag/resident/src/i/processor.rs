use crate::h::queues::Queues;

pub(crate) struct Processor<D, T, E, O, V, R, OE, PL> {
    pub(crate) planner: PL,
    pub(crate) queues: Queues<D, T, E, O, V, R, OE>,
}
