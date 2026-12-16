use crate::o::handle_factory::HandleFactory;
use crate::o::subengine_factory::SubengineFactory;

pub(crate) enum JobEngine<D, T, E, V, R, OE> {
    Plain(SubengineFactory<D, T, E, V, R, OE>),
    Handle(HandleFactory<D, T, E, V, R, OE>),
}
